use super::device_service::DeviceService;
use crate::devices::transport;
use crate::devices::workspace_link::{HeardStream, ServiceLink, run_link};
use crate::protocol::{Target, certificate_fingerprint};
use serde_json::json;
use std::io;
use std::time::Duration;
use tokio::net::TcpStream;
use tokio::time::timeout;
use tokio_rustls::TlsAcceptor;
use tokio_tungstenite::accept_async;

const HANDSHAKE_LIMIT: Duration = Duration::from_secs(10);

impl DeviceService {
    /// Keeps one Mac's connection until it ends. This thread belongs to the connection.
    pub(super) fn serve_workspace_link(&self, mut socket: std::net::TcpStream) -> io::Result<()> {
        let certificate = transport::receive_certificate(&mut socket)?;
        let device = certificate_fingerprint(&certificate);
        let config = transport::server_config(&self.identity, vec![certificate])?;
        socket.set_nonblocking(true)?;

        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        runtime.block_on(async {
            let accept = async {
                let socket = TcpStream::from_std(socket)?;
                let stream = TlsAcceptor::from(config).accept(socket).await?;
                let proven = stream
                    .get_ref()
                    .1
                    .peer_certificates()
                    .and_then(|list| list.first())
                    .is_some_and(|proven| certificate_fingerprint(proven) == device);
                if !proven {
                    return Err(io::Error::new(
                        io::ErrorKind::PermissionDenied,
                        "This device did not prove its identity",
                    ));
                }
                accept_async(HeardStream::new(stream))
                    .await
                    .map_err(io::Error::other)
            };
            let socket = timeout(HANDSHAKE_LIMIT, accept).await??;

            let (link, messages) = ServiceLink::new();
            self.links.add(&device, link.clone());
            // Check after adding. Access removed before now is seen here, and access removed later
            // closes the connection.
            if self.has_tool_access(&device) {
                run_link(socket, messages, |message| link.receive(&message)).await;
            }
            self.links.remove(&device, &link);
            Ok(())
        })
    }

    fn has_tool_access(&self, device: &str) -> bool {
        let Some(handler) = self.service_handler.lock().unwrap().clone() else {
            return false;
        };
        let sender = Target {
            id: device.into(),
            name: String::new(),
        };
        handler(sender, json!({"workspace_action": "tool_access"}))
            .is_ok_and(|reply| reply["allowed"] == true)
    }

    /// Ends the connections of Macs that lost Tool access in every workspace.
    pub(crate) fn close_links_without(&self, has_tool_access: impl Fn(&str) -> bool) {
        self.links.retain(has_tool_access);
    }
}
