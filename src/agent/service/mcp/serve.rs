use super::mcp_server::{McpRequest, McpServer};
use crate::service::workspace_service::WorkspaceService;
use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use std::io;
use std::net::{Ipv4Addr, TcpListener};
use std::path::PathBuf;
use std::sync::Arc;

/// Tailscale adds HTTPS and passes requests from the tailnet to this port.
const PORT: u16 = 47323;
const LARGEST_REQUEST: usize = 10 * 1024 * 1024;

pub(in crate::service) fn serve(
    service: Arc<WorkspaceService>,
    test_client: PathBuf,
) -> io::Result<()> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, PORT))?;
    listener.set_nonblocking(true)?;
    let server = Arc::new(McpServer {
        service,
        test_client,
    });
    let router = Router::new()
        .route("/mcp", post(receive))
        .layer(DefaultBodyLimit::max(LARGEST_REQUEST))
        .with_state(server);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;

    std::thread::Builder::new()
        .name("mcp".into())
        .spawn(move || {
            let result = runtime.block_on(async {
                let listener = tokio::net::TcpListener::from_std(listener)?;
                axum::serve(listener, router).await
            });
            eprintln!("The MCP address stopped: {result:?}");
        })?;
    Ok(())
}

async fn receive(
    State(server): State<Arc<McpServer>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let authorization = headers.get(header::AUTHORIZATION);
    let authorization = authorization.and_then(|value| value.to_str().ok());
    let request = McpRequest {
        from_web_page: headers.contains_key(header::ORIGIN),
        token: authorization.and_then(|value| Some(value.strip_prefix("Bearer ")?.to_owned())),
        body: body.to_vec(),
    };
    // A tool call can wait for most of a minute. It continues if the client hangs up.
    let answer = tokio::task::spawn_blocking(move || server.answer(request)).await;
    match answer {
        Ok((StatusCode::UNAUTHORIZED, _)) => {
            let challenge = [(header::WWW_AUTHENTICATE, "Bearer")];
            (StatusCode::UNAUTHORIZED, challenge).into_response()
        }
        Ok((status, Some(reply))) => (status, Json(reply)).into_response(),
        Ok((status, None)) => status.into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}
