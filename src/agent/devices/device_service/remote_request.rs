use crate::devices::device_store::Device;
use crate::devices::tool_store::Tool;
use crate::devices::transport;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::io;

#[derive(Serialize, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub(in crate::devices) enum RemoteRequest {
    Service {
        request: Value,
    },
    Pair {
        secret: String,
        device: Device,
    },
    Describe,
    RequestAccess {
        device: Device,
    },
    PairingStatus {
        id: String,
    },
    Info,
    #[cfg(not(target_os = "ios"))]
    Transfer {
        request: crate::devices::file_transfer::StreamRequest,
    },
    Submit {
        id: String,
        tool: Tool,
    },
    Status {
        id: String,
    },
    Cancel {
        id: String,
    },
}

#[derive(Deserialize, Serialize)]
#[serde(untagged)]
pub(super) enum WireRequest {
    Addressed {
        destination: String,
        request: RemoteRequest,
    },
    Bootstrap(RemoteRequest),
}

impl WireRequest {
    pub(super) fn for_destination(self, local_id: &str) -> io::Result<RemoteRequest> {
        match self {
            Self::Addressed {
                destination,
                request,
            } if destination == local_id => Ok(request),
            Self::Bootstrap(
                request @ (RemoteRequest::Describe
                | RemoteRequest::Pair { .. }
                | RemoteRequest::PairingStatus { .. }
                | RemoteRequest::RequestAccess { .. }
                | RemoteRequest::Info),
            ) => Ok(request),
            _ => Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Incorrect request destination",
            )),
        }
    }
}

pub(in crate::devices) fn response(result: io::Result<Value>) -> Value {
    match result {
        Ok(value) => json!({"ok": true, "result": value}),
        Err(error) => {
            json!({"ok": false, "error": error.to_string(), "denied":error.kind() == io::ErrorKind::PermissionDenied})
        }
    }
}

pub(super) fn read_result(stream: &mut impl io::Read) -> io::Result<Value> {
    let response: Value = transport::receive(stream)?;
    if response["ok"] != true {
        let kind = if response["denied"] == true {
            io::ErrorKind::PermissionDenied
        } else {
            io::ErrorKind::Other
        };
        return Err(io::Error::new(
            kind,
            response["error"]
                .as_str()
                .unwrap_or("Device request failed"),
        ));
    }
    Ok(response["result"].clone())
}

#[cfg(test)]
mod destination_tests {
    use super::*;

    #[test]
    fn tool_requests_require_the_receiving_device_id() {
        let request = || RemoteRequest::Status {
            id: uuid::Uuid::new_v4().to_string(),
        };
        assert!(
            WireRequest::Bootstrap(request())
                .for_destination("mini")
                .is_err()
        );
        let wrong = WireRequest::Addressed {
            destination: "phone".into(),
            request: request(),
        };
        assert!(wrong.for_destination("mini").is_err());
        let correct = WireRequest::Addressed {
            destination: "mini".into(),
            request: request(),
        };
        assert!(correct.for_destination("mini").is_ok());
    }
}
