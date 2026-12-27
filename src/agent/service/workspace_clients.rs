use super::workspace_registry::Workspace;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Clone, Deserialize, Serialize, PartialEq)]
pub(super) struct WorkspaceClient {
    name: String,
    /// The first CLI to ask holds the client until its request is decided or expires.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pairing: Option<PairingRequest>,
    /// Starts when pairing succeeds.
    last_seen: Option<u64>,
}

#[derive(Clone, Deserialize, Serialize, PartialEq)]
struct PairingRequest {
    code: String,
    expires_at: u64,
}

impl Workspace {
    pub(super) fn clients(&self, now: u64) -> BTreeMap<&str, Value> {
        let mut clients = BTreeMap::new();
        for (id, client) in &self.client_by_id {
            let pairing = client
                .pairing
                .as_ref()
                .filter(|request| now < request.expires_at);
            let listed = json!({
                "name": client.name,
                "pairing": pairing,
                "last_seen": client.last_seen
            });
            clients.insert(id.as_str(), listed);
        }
        clients
    }
}

#[cfg(test)]
#[path = "workspace_clients_test.rs"]
mod workspace_clients_test;
