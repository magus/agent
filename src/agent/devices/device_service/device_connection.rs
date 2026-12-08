use super::device_service::DeviceService;
use super::remote_request::{RemoteRequest, WireRequest, read_result, response};
use crate::devices::{discovery, tailscale, transport};
use crate::protocol::Endpoint;
use crate::protocol::certificate_fingerprint;
use serde_json::{Value, json};
use std::io::{self, Read};
use std::net::{SocketAddr, TcpListener};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

impl DeviceService {
    pub(in crate::devices) fn call(&self, host: &str, request: RemoteRequest) -> io::Result<Value> {
        self.call_when_authorized(host, request, |send| send())
    }

    pub(in crate::devices) fn call_when_authorized(
        &self,
        host: &str,
        request: RemoteRequest,
        authorize: impl FnOnce(&mut dyn FnMut() -> io::Result<()>) -> io::Result<()>,
    ) -> io::Result<Value> {
        if matches!(
            request,
            RemoteRequest::Pair { .. } | RemoteRequest::RequestAccess { .. }
        ) {
            return Err(io::Error::other("Use an invitation to pair"));
        }
        let peer = self.store.lock().unwrap().peer(host)?;
        let destination = peer.device.id();
        let mut connection = transport::connect(
            peer.device.address,
            peer.device.certificate,
            Some(&self.identity),
        )?;
        let wire = WireRequest::Addressed {
            destination,
            request,
        };
        authorize(&mut || transport::send(&mut connection, &wire))?;
        read_result(&mut connection)
    }

    pub(super) fn listen(self: &Arc<Self>, address: SocketAddr) -> io::Result<()> {
        validate_address(address)?;
        self.listen_at(address)
    }

    pub(super) fn listen_at(self: &Arc<Self>, address: SocketAddr) -> io::Result<()> {
        let mut listening = self.listening.lock().unwrap();
        if let Some(current) = *listening {
            if current == address {
                return Ok(());
            }
            return Err(io::Error::other(
                "Restart Agent before changing its listening address",
            ));
        }
        let listener = TcpListener::bind(address)?;
        let bound_address = listener.local_addr()?;
        self.accept_connections(listener)?;
        *listening = Some(bound_address);
        Ok(())
    }

    pub(super) fn accept_connections(self: &Arc<Self>, listener: TcpListener) -> io::Result<()> {
        let service = self.clone();
        let active_count = Arc::new(AtomicUsize::new(0));
        std::thread::Builder::new()
            .name("device-listener".into())
            .spawn(move || {
                for socket in listener.incoming().flatten() {
                    if active_count.fetch_add(1, Ordering::Relaxed) >= 8 {
                        active_count.fetch_sub(1, Ordering::Relaxed);
                        continue;
                    }
                    let service = service.clone();
                    let active_count = active_count.clone();
                    std::thread::spawn(move || {
                        let _ = service.serve(socket);
                        active_count.fetch_sub(1, Ordering::Relaxed);
                    });
                }
            })?;
        Ok(())
    }

    fn serve(&self, mut socket: std::net::TcpStream) -> io::Result<()> {
        socket.set_read_timeout(Some(Duration::from_secs(10)))?;
        socket.set_write_timeout(Some(Duration::from_secs(10)))?;
        let mut first_byte = [0];
        socket.peek(&mut first_byte)?;
        if first_byte[0] == b'A' {
            return discovery::answer(&mut socket, &self.description()?);
        }
        if first_byte[0] == b'W' {
            return self.workspace_connection(socket);
        }
        let source_address = socket.peer_addr()?;
        let certificate_list = self
            .store
            .lock()
            .unwrap()
            .peer_list
            .iter()
            .filter(|peer| peer.may_control_us)
            .map(|peer| peer.device.certificate.clone())
            .collect();
        let config = transport::server_config(&self.identity, certificate_list)?;
        let connection = rustls::ServerConnection::new(config).map_err(io::Error::other)?;
        let mut stream = rustls::StreamOwned::new(connection, socket);
        let wire: WireRequest = transport::receive_limited(&mut stream, 8 * 1024 * 1024)?;
        let request =
            match wire.for_destination(&certificate_fingerprint(&self.identity.certificate)) {
                Ok(request) => request,
                Err(error) => return transport::send(&mut stream, &response(Err(error))),
            };
        let peer_id = stream
            .conn
            .peer_certificates()
            .and_then(|list| list.first())
            .map(|certificate| certificate_fingerprint(certificate));
        #[cfg(not(target_os = "ios"))]
        if let RemoteRequest::Transfer { request } = request {
            let Some(peer_id) = peer_id else {
                return transport::send(
                    &mut stream,
                    &response(Err(io::Error::other("Device is not authorized"))),
                );
            };
            if self.port == 47322 || self.service_handler.lock().unwrap().is_some() {
                return transport::send(
                    &mut stream,
                    &response(Err(io::Error::other("Use a workspace file transfer"))),
                );
            }
            return self.serve_transfer(&mut stream, Some(&peer_id), None, request);
        }
        let result = match request {
            RemoteRequest::RequestAccess { device } => (|| {
                if source_address.ip() != device.address.ip() {
                    return Err(io::Error::other(
                        "Pairing source does not match device address",
                    ));
                }
                tailscale::identify(source_address)?;
                let device = self.verify_device(device)?;
                self.accept_request(device)
            })(),
            RemoteRequest::Pair { ref device, .. }
                if source_address.ip() != device.address.ip() =>
            {
                Err(io::Error::other(
                    "Pairing source does not match device address",
                ))
            }
            request => self.dispatch(peer_id.as_deref(), request),
        };
        transport::send(&mut stream, &response(result))
    }

    fn workspace_connection(&self, mut socket: std::net::TcpStream) -> io::Result<()> {
        let handler = self
            .service_handler
            .lock()
            .unwrap()
            .clone()
            .ok_or_else(|| io::Error::other("This device does not host workspaces"))?;
        let mut marker = [0];
        socket.read_exact(&mut marker)?;
        let certificate: Vec<u8> = transport::receive_limited(&mut socket, 64 * 1024)?;
        let device_id_expected = certificate_fingerprint(&certificate);
        let config = transport::server_config(&self.identity, vec![certificate])?;
        let connection = rustls::ServerConnection::new(config).map_err(io::Error::other)?;
        let mut stream = rustls::StreamOwned::new(connection, socket);
        let wire: WorkspaceCall = transport::receive_limited(&mut stream, 8 * 1024 * 1024)?;
        let result = (|| {
            let authenticated = stream
                .conn
                .peer_certificates()
                .and_then(|list| list.first())
                .map(|cert| certificate_fingerprint(cert));
            if authenticated.as_deref() != Some(&device_id_expected)
                || wire.destination != self.local_target().id
            {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "Workspace device identity mismatch",
                ));
            }
            let sender = crate::protocol::Target {
                id: device_id_expected,
                name: wire.name.chars().take(100).collect(),
            };
            handler(sender, wire.request)
        })();
        transport::send(&mut stream, &response(result))
    }

    pub(crate) fn configured_workspace_call(
        &self,
        host: &Endpoint,
        request: Value,
    ) -> io::Result<Value> {
        send_workspace_service_request(host, &self.identity, self.local_target().name, request)
    }

    pub(super) fn dispatch(
        &self,
        peer_id: Option<&str>,
        request: RemoteRequest,
    ) -> io::Result<Value> {
        if let RemoteRequest::Pair { secret, device } = request {
            validate_address(device.address)?;
            if device.name.is_empty() || device.name.len() > 100 || device.certificate.len() > 16384
            {
                return Err(io::Error::other("Invalid device identity"));
            }
            let mut roots = rustls::RootCertStore::empty();
            roots
                .add(rustls::pki_types::CertificateDer::from(
                    device.certificate.clone(),
                ))
                .map_err(|_| io::Error::other("Invalid device certificate"))?;
            let mut invitation_by_secret = self.invitation_by_secret.lock().unwrap();
            let invitation = invitation_by_secret
                .get_mut(&secret)
                .filter(|invitation| invitation.created.elapsed() < Duration::from_secs(600))
                .ok_or_else(|| io::Error::other("Invitation is invalid or expired"))?;
            let id = device.id();
            if invitation
                .claimed_by
                .as_ref()
                .is_some_and(|claimed| claimed != &id)
            {
                return Err(io::Error::other("Invitation already used"));
            }
            invitation.claimed_by = Some(id.clone());
            drop(invitation_by_secret);
            let device = self.verify_device(device)?;
            return self.accept_request(device);
        }
        if matches!(request, RemoteRequest::Describe) {
            return Ok(serde_json::to_value(self.description()?)?);
        }
        if let RemoteRequest::PairingStatus { id } = request {
            return Ok(json!({"status": self.pairing_status(&id)}));
        }

        let store = self.store.lock().unwrap();
        let peer_id = peer_id.ok_or_else(|| {
            io::Error::new(io::ErrorKind::PermissionDenied, "Device is not authorized")
        })?;
        if !store
            .peer_list
            .iter()
            .any(|peer| peer.may_control_us && peer.device.id() == peer_id)
        {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Device is not authorized",
            ));
        }
        if let RemoteRequest::Service { request } = request {
            let peer = store
                .peer_list
                .iter()
                .find(|peer| peer.device.id() == peer_id)
                .unwrap();
            let sender = crate::protocol::Target {
                id: peer_id.into(),
                name: peer.display_name().to_owned(),
            };
            let handler = self
                .service_handler
                .lock()
                .unwrap()
                .clone()
                .ok_or_else(|| {
                    io::Error::other("This device does not host the central service.")
                })?;
            // This authenticated request is admitted. Revocation rejects subsequent requests.
            drop(store);
            return handler(sender, request);
        }

        // Hold authorization through dispatch so revocation cannot race a new submission.
        match request {
            RemoteRequest::Service { .. } => unreachable!("service requests handled above"),
            #[cfg(not(target_os = "ios"))]
            RemoteRequest::Transfer { .. } => {
                Err(io::Error::other("Use the streaming copy operation"))
            }
            RemoteRequest::Info => {
                let mut info = serde_json::to_value(self.device_tools())?;
                info["id"] = certificate_fingerprint(&self.identity.certificate).into();
                info["name"] = json!(store.name);
                Ok(info)
            }
            RemoteRequest::Submit { .. }
            | RemoteRequest::Status { .. }
            | RemoteRequest::Cancel { .. }
                if !self.execution_device =>
            {
                Err(io::Error::other(
                    "The central service is not an execution target.",
                ))
            }
            RemoteRequest::Submit { id, tool } => Ok(serde_json::to_value(
                self.tools.submit(peer_id, &id, tool)?,
            )?),
            RemoteRequest::Status { id } => {
                Ok(serde_json::to_value(self.tools.get(peer_id, &id)?)?)
            }
            RemoteRequest::Cancel { id } => {
                Ok(serde_json::to_value(self.tools.cancel(peer_id, &id)?)?)
            }
            RemoteRequest::Pair { .. }
            | RemoteRequest::Describe
            | RemoteRequest::PairingStatus { .. } => unreachable!(),
            RemoteRequest::RequestAccess { .. } => Err(io::Error::other(
                "Pairing requires a verified Tailscale connection",
            )),
        }
    }
}

pub(super) fn validate_address(address: SocketAddr) -> io::Result<()> {
    let allowed = match address.ip() {
        std::net::IpAddr::V4(ip) => {
            ip.is_loopback() || (ip.octets()[0] == 100 && (64..=127).contains(&ip.octets()[1]))
        }
        std::net::IpAddr::V6(ip) => ip.is_loopback(),
    };
    if !allowed || address.port() == 0 {
        return Err(io::Error::other(
            "Use a Tailscale IPv4 address and a nonzero port",
        ));
    }
    Ok(())
}

pub(crate) fn workspace_service_request(name: String, request: Value) -> io::Result<Value> {
    use crate::devices::identity::Identity;
    use std::sync::{Arc, Mutex};

    static IDENTITY: Mutex<Option<Arc<Identity>>> = Mutex::new(None);
    let identity = {
        let mut saved = IDENTITY.lock().unwrap();
        match &*saved {
            Some(identity) => Arc::clone(identity),
            None => {
                let identity = Arc::new(Identity::load()?);
                *saved = Some(Arc::clone(&identity));
                identity
            }
        }
    };
    let host = crate::devices::configured_service()?;

    send_workspace_service_request(&host, &identity, name, request)
}

fn send_workspace_service_request(
    host: &Endpoint,
    identity: &crate::devices::identity::Identity,
    name: String,
    request: Value,
) -> io::Result<Value> {
    let mut stream = transport::connect_with_preface(
        host.address,
        host.certificate.clone(),
        Some(identity),
        true,
    )?;
    let wire = WorkspaceCall {
        destination: host.id(),
        name,
        request,
    };
    transport::send(&mut stream, &wire)?;
    read_result(&mut stream)
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct WorkspaceCall {
    destination: String,
    name: String,
    request: Value,
}
