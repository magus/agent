use super::heard_stream::HeardStream;
use super::link_message::LINK_MARKER;
use super::mac_requests::MacRequests;
use super::run_link::run_link;
use crate::devices::configured_service;
use crate::devices::device_service::{app_identity, workspace_service_request};
use crate::devices::identity::Identity;
use crate::devices::tool_store::ToolStore;
use crate::devices::transport;
use crate::protocol::{Endpoint, certificate_fingerprint};
use serde_json::json;
use std::convert::Infallible;
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use tokio::net::TcpStream;
use tokio::sync::mpsc::unbounded_channel;
use tokio::time::timeout;
use tokio_rustls::TlsConnector;
use tokio_tungstenite::client_async;

const HANDSHAKE_LIMIT: Duration = Duration::from_secs(10);
const ACCESS_CHECK_INTERVAL: Duration = Duration::from_secs(5);
const LONGEST_RETRY_DELAY: Duration = Duration::from_secs(15);

/// Keeps this Mac connected to the service while a workspace gives it Tool access.
pub(crate) fn keep_connected(runtime_dir: PathBuf, name: String) -> io::Result<()> {
    thread::Builder::new()
        .name("workspace-link".into())
        .spawn(move || {
            loop {
                let Err(error) = run(&runtime_dir, &name);
                eprintln!("This Mac's tools are unavailable: {error}");
                thread::sleep(LONGEST_RETRY_DELAY);
            }
        })?;
    Ok(())
}

fn run(runtime_dir: &Path, name: &str) -> io::Result<Infallible> {
    std::fs::create_dir_all(runtime_dir)?;
    // Another copy of Agent may still be quitting. Only one may answer for this Mac.
    let only_copy = File::create(runtime_dir.join("workspace_link.lock"))?;
    only_copy.lock()?;
    // A file transfer that ends early must return an error here instead of ending the app.
    unsafe { libc::signal(libc::SIGPIPE, libc::SIG_IGN) };

    let identity = app_identity()?;
    let id = certificate_fingerprint(&identity.certificate);
    let tools = ToolStore::new(runtime_dir.into(), id);
    tools.keep_deleting_old_results()?;
    let mut delay = Duration::from_secs(1);
    loop {
        let connected = has_tool_access(name).and_then(|allowed| {
            if allowed {
                serve_link(&configured_service()?, &identity, &tools)?;
            }
            Ok(allowed)
        });
        delay = match connected {
            Ok(true) => Duration::from_secs(1),
            Ok(false) => ACCESS_CHECK_INTERVAL,
            Err(_) => (delay * 2).min(LONGEST_RETRY_DELAY),
        };
        thread::sleep(delay);
    }
}

fn has_tool_access(name: &str) -> io::Result<bool> {
    let request = json!({"workspace_action": "tool_access"});
    let reply = workspace_service_request(name.into(), request)?;
    Ok(reply["allowed"] == true)
}

/// Opens one connection and answers requests until it ends.
pub(super) fn serve_link(
    service: &Endpoint,
    identity: &Identity,
    tools: &Arc<ToolStore>,
) -> io::Result<()> {
    let config = transport::client_config(service.certificate.clone(), Some(identity))?;
    let mut socket = transport::open_socket(service.address)?;
    transport::send_certificate(&mut socket, identity, LINK_MARKER)?;
    socket.set_nonblocking(true)?;

    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    runtime.block_on(async {
        let connect = async {
            let socket = TcpStream::from_std(socket)?;
            let stream = TlsConnector::from(config)
                .connect(transport::server_name(), socket)
                .await?;
            let (socket, _) = client_async("wss://agent.local/", HeardStream::new(stream))
                .await
                .map_err(io::Error::other)?;
            Ok::<_, io::Error>(socket)
        };
        let socket = timeout(HANDSHAKE_LIMIT, connect).await??;
        let (outgoing, messages) = unbounded_channel();
        let mut requests = MacRequests::new(tools.clone(), outgoing);
        run_link(socket, messages, |message| requests.receive(&message)).await;
        Ok(())
    })
}
