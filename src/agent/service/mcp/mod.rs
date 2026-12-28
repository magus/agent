//! The HTTPS address where other AI apps use a workspace's tools.

mod mcp_server;
mod serve;
mod test_client;

pub(super) use serve::serve;

#[cfg(test)]
mod mcp_server_test;
