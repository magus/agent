use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CopyRequest {
    pub source: Endpoint,
    pub destination: Endpoint,
    #[serde(default)]
    pub overwrite: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Endpoint {
    #[serde(default = "local")]
    pub device: String,
    pub path: PathBuf,
}

fn local() -> String {
    "local".into()
}
