use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::net::SocketAddr;

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Endpoint {
    pub name: String,
    pub address: SocketAddr,
    pub certificate: Vec<u8>,
}

impl Endpoint {
    pub(crate) fn id(&self) -> String {
        certificate_fingerprint(&self.certificate)
    }
}

pub(crate) fn certificate_fingerprint(certificate: &[u8]) -> String {
    format!("{:x}", Sha256::digest(certificate))
}
