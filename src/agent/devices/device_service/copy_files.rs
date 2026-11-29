use super::device_service::DeviceService;
use super::remote_request::{RemoteRequest, WireRequest};
use crate::devices::device_store::Peer;
use crate::devices::file_transfer::{
    CopyRequest, MANIFEST_LIMIT, Manifest, StreamRequest, copy_bytes,
};
use crate::devices::transport;
use serde_json::Value;
use std::io::{self, Read, Write};
use std::os::unix::net::UnixStream;
use std::thread;

trait Channel: Read + Write {}
impl<T: Read + Write> Channel for T {}

impl DeviceService {
    pub(in crate::devices) fn copy_from_cli(&self, mut request: CopyRequest) -> io::Result<Value> {
        let local_id = self.local_target().id;
        for endpoint in [&mut request.source, &mut request.destination] {
            if endpoint.device != "local" && endpoint.device != local_id {
                endpoint.device = self
                    .store
                    .lock()
                    .unwrap()
                    .peer(&endpoint.device)?
                    .device
                    .id();
            }
        }
        self.copy_files(&request, || Ok(()))
    }

    pub(crate) fn copy_files(
        &self,
        request: &CopyRequest,
        check: impl Fn() -> io::Result<()>,
    ) -> io::Result<Value> {
        self.copy_files_in(request, None, check)
    }

    pub(crate) fn copy_files_in(
        &self,
        request: &CopyRequest,
        transfer_directory: Option<&std::path::Path>,
        check: impl Fn() -> io::Result<()>,
    ) -> io::Result<Value> {
        let local_id = self.local_target().id;
        let peer_for = |host: &str| -> io::Result<Option<Peer>> {
            if host == "local" || host == local_id {
                return Ok(None);
            }
            let peer = self.store.lock().unwrap().peer(host)?;
            if peer.device.id() != host {
                return Err(io::Error::other("Use a paired device ID"));
            }
            Ok(Some(peer))
        };
        check()?;
        let source_peer = peer_for(&request.source.device)?;
        let destination_peer = peer_for(&request.destination.device)?;
        let check_access = || {
            check()?;
            let store = self.store.lock().unwrap();
            for peer in [&source_peer, &destination_peer].into_iter().flatten() {
                if !store.peer_list.iter().any(|current| {
                    current.target && current.device.certificate == peer.device.certificate
                }) {
                    return Err(io::Error::new(
                        io::ErrorKind::PermissionDenied,
                        "Device access was revoked",
                    ));
                }
            }
            Ok(())
        };
        thread::scope(|scope| {
            let mut source = self.transfer_channel(
                scope,
                source_peer.as_ref(),
                transfer_directory,
                StreamRequest::Read {
                    path: request.source.path.clone(),
                },
            )?;
            let source_result = read_response(&mut source)?;
            let manifest: Manifest = serde_json::from_value(source_result)?;
            let (size, file_count) = manifest.validate()?;
            check()?;
            let write = StreamRequest::Write {
                path: request.destination.path.clone(),
                overwrite: request.overwrite,
                manifest,
            };
            let mut destination =
                self.transfer_channel(scope, destination_peer.as_ref(), transfer_directory, write)?;
            read_response(&mut destination)?;
            copy_bytes(&mut source, &mut destination, size, None, |_| {
                check_access()
            })?;
            let digest: String = transport::receive_limited(&mut source, 128)?;
            check_access()?;
            transport::send(&mut destination, &digest)?;
            let receipt = read_response(&mut destination)?;
            if receipt["sha256"] != digest
                || receipt["size"] != size
                || receipt["file_count"] != file_count
            {
                return Err(io::Error::other(
                    "Destination receipt does not match the transfer",
                ));
            }
            Ok(receipt)
        })
    }

    pub(crate) fn read_capture(
        &self,
        host: &str,
        path: std::path::PathBuf,
        check: impl Fn() -> io::Result<()>,
    ) -> io::Result<Vec<u8>> {
        use sha2::{Digest, Sha256};
        check()?;
        let peer = if host == self.local_target().id {
            None
        } else {
            let peer = self.store.lock().unwrap().peer(host)?;
            if !peer.target || peer.device.id() != host {
                return Err(io::Error::other("Capture requires a paired device ID"));
            }
            Some(peer)
        };
        thread::scope(|scope| {
            let mut channel =
                self.transfer_channel(scope, peer.as_ref(), None, StreamRequest::Read { path })?;
            let manifest: Manifest = serde_json::from_value(read_response(&mut channel)?)?;
            let size = manifest.screenshot_size()?;
            let mut bytes = Vec::with_capacity(size as usize);
            let mut hash = Sha256::new();
            let check_access = || {
                check()?;
                if let Some(peer) = &peer
                    && !self.store.lock().unwrap().peer_list.iter().any(|current| {
                        current.target && current.device.certificate == peer.device.certificate
                    })
                {
                    return Err(io::Error::other("Device access was revoked"));
                }
                Ok(())
            };
            copy_bytes(&mut channel, &mut bytes, size, Some(&mut hash), |_| {
                check_access()
            })?;
            let digest: String = transport::receive_limited(&mut channel, 128)?;
            if digest != format!("{:x}", hash.finalize()) {
                return Err(io::Error::other("Screenshot SHA-256 mismatch"));
            }
            check_access()?;
            Ok(bytes)
        })
    }

    fn transfer_channel<'scope>(
        &'scope self,
        scope: &'scope thread::Scope<'scope, '_>,
        peer: Option<&Peer>,
        transfer_directory: Option<&'scope std::path::Path>,
        request: StreamRequest,
    ) -> io::Result<Box<dyn Channel>> {
        let Some(peer) = peer else {
            let (client, mut server) = UnixStream::pair()?;
            scope.spawn(move || {
                let _ = self.serve_transfer(&mut server, None, transfer_directory, request);
            });
            return Ok(Box::new(client));
        };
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
}

fn read_response(channel: &mut impl Read) -> io::Result<Value> {
    let mut reply: Value = transport::receive_limited(channel, MANIFEST_LIMIT)?;
    if reply["ok"] != true {
        return Err(io::Error::other(
            reply["error"].as_str().unwrap_or("Transfer failed"),
        ));
    }
    Ok(reply["result"].take())
}
