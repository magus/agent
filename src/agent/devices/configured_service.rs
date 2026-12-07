use crate::protocol::Endpoint;
use std::io;

pub(crate) fn configured_service() -> io::Result<Endpoint> {
    #[cfg(any(not(target_os = "ios"), target_abi = "sim"))]
    if let Some(path) = crate::devices::local_service_file() {
        let service: Endpoint = serde_json::from_slice(&std::fs::read(path)?)?;
        if !service.address.ip().is_loopback() {
            return Err(io::Error::other(
                "Local workspace service must use loopback",
            ));
        }
        return Ok(service);
    }

    Ok(Endpoint {
        name: "Agent service".into(),
        address: ([100, 122, 16, 74], 47322).into(),
        certificate: include_bytes!("workspace_service.der").to_vec(),
    })
}
