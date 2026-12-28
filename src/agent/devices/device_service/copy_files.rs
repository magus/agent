use super::device_service::DeviceService;
use super::remote_request::{RemoteRequest, WireRequest};
use crate::devices::device_store::Peer;
use crate::devices::file_transfer::{
    Channel, CopyRequest, Endpoint, FilePlace, StreamRequest, copy_files, serve_transfer,
};
use crate::devices::transport;
use serde_json::Value;
use std::io::{self, Read, Write};
use std::os::unix::net::UnixStream;
use std::thread;

impl DeviceService {
    /// Copies between this device and the devices paired with it directly.
    pub(in crate::devices) fn copy_between_paired_devices(
        &self,
        request: &CopyRequest,
    ) -> io::Result<Value> {
        let source = self.paired_device(&request.source)?;
        let destination = self.paired_device(&request.destination)?;
        let check = || {
            let store = self.store.lock().unwrap();
            for peer in [&source, &destination].into_iter().flatten() {
                if !store.peer_list.iter().any(|current| {
                    current.target && current.device.certificate == peer.device.certificate
                }) {
                    return Err(denied("Device access was revoked"));
                }
            }
            Ok(())
        };
        thread::scope(|scope| {
            let open = |endpoint: &Endpoint, request: StreamRequest| {
                if let Some(peer) = self.paired_device(endpoint)? {
                    return self.paired_transfer(&peer, request);
                }
                let (near, mut far) = UnixStream::pair()?;
                scope.spawn(move || {
                    let _ = self.serve_files(&mut far, None, request);
                });
                Ok(Box::new(near) as Box<dyn Channel>)
            };
            copy_files(request, open, check)
        })
    }

    /// None means this device.
    fn paired_device(&self, endpoint: &Endpoint) -> io::Result<Option<Peer>> {
        if endpoint.device == "local" || endpoint.device == self.local_target().id {
            return Ok(None);
        }
        self.store.lock().unwrap().peer(&endpoint.device).map(Some)
    }

    fn paired_transfer(&self, peer: &Peer, request: StreamRequest) -> io::Result<Box<dyn Channel>> {
        let mut channel = transport::connect(
            peer.device.address,
            peer.device.certificate.clone(),
            Some(&self.identity),
        )?;
        let addressed = WireRequest::Addressed {
            destination: peer.device.id(),
            request: RemoteRequest::Transfer { request },
        };
        transport::send(&mut channel, &addressed)?;
        Ok(Box::new(channel))
    }

    pub(super) fn serve_files(
        &self,
        channel: &mut (impl Read + Write),
        peer: Option<&str>,
        request: StreamRequest,
    ) -> io::Result<()> {
        let place = match &self.store_path {
            Some(_) if self.runs_tools() => FilePlace::Anywhere,
            Some(path) => FilePlace::Folder {
                path: path.with_file_name("transfers"),
                changes: &self.transfers,
            },
            None => return Err(io::Error::other("Choose a workspace for this transfer")),
        };
        let check = || match peer {
            Some(id) if !self.may_control_us(id) => Err(denied("Device is not authorized")),
            _ => Ok(()),
        };
        serve_transfer(channel, &place, request, &check)
    }

    fn may_control_us(&self, id: &str) -> bool {
        let store = self.store.lock().unwrap();
        store
            .peer_list
            .iter()
            .any(|peer| peer.may_control_us && peer.device.id() == id)
    }
}

fn denied(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, message)
}
