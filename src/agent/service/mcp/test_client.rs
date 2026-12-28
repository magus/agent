use crate::devices::ToolCaller;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::fs;
use std::io;
use std::path::Path;
use std::sync::Arc;

/// One client with one Mac, until browser sign-in replaces it. The file holds only a hash of the
/// client's token. Deleting the file ends its access at once.
#[derive(Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub(super) struct TestClient {
    token_hash: String,
    pub workspace_id: String,
    device_id: String,
}

impl TestClient {
    pub fn with_token(file: &Path, token: &str) -> Option<Self> {
        let hash = format!("{:x}", Sha256::digest(token));
        Self::load(file)
            .ok()
            .filter(|client| client.token_hash == hash)
    }

    fn load(file: &Path) -> io::Result<Self> {
        serde_json::from_slice(&fs::read(file)?).map_err(io::Error::other)
    }

    pub fn caller(&self, file: &Path) -> ToolCaller {
        let client = self.clone();
        let file = file.to_owned();
        ToolCaller {
            id: format!("client-{}", self.token_hash),
            send_with_access: Arc::new(move |device, send| {
                let allowed = Self::load(&file).is_ok_and(|current| current == client);
                if !allowed || device != client.device_id {
                    return Err(io::Error::new(
                        io::ErrorKind::PermissionDenied,
                        "This client cannot use this device.",
                    ));
                }
                send()
            }),
            uses_transfers: false,
        }
    }
}
