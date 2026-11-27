use super::manifest::Manifest;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize)]
#[serde(tag = "direction", rename_all = "snake_case", deny_unknown_fields)]
pub(in crate::devices) enum StreamRequest {
    Read {
        path: PathBuf,
    },
    Write {
        path: PathBuf,
        overwrite: bool,
        manifest: Manifest,
    },
}
