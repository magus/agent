mod manifest;
mod staging;
mod stream;

#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub(super) use manifest::Manifest;
#[cfg(not(target_os = "ios"))]
pub(super) use stream::copy_bytes;
pub(super) use stream::{MANIFEST_LIMIT, receive_files, send_files};

#[cfg(not(target_os = "ios"))]
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CopyRequest {
    pub source: Endpoint,
    pub destination: Endpoint,
    #[serde(default)]
    pub overwrite: bool,
}

#[cfg(not(target_os = "ios"))]
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Endpoint {
    #[serde(default = "local")]
    pub device: String,
    pub path: PathBuf,
}

#[cfg(not(target_os = "ios"))]
fn local() -> String {
    "local".into()
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "direction", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum StreamRequest {
    Read {
        path: PathBuf,
    },
    Write {
        path: PathBuf,
        overwrite: bool,
        manifest: Manifest,
    },
}
