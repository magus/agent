use crate::devices::device_service::RemoteRequest;
use crate::devices::file_transfer::CopyRequest;
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;

#[derive(Serialize, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum LocalRequest {
    Copy(CopyRequest),
    List,
    Configure {
        address: SocketAddr,
        name: String,
    },
    Invite,
    Pair {
        invitation: String,
    },
    Approve {
        id: String,
    },
    RevokeAccess {
        id: String,
    },
    RemoveTarget {
        id: String,
    },
    Decline {
        id: String,
    },
    AllowRequests {
        id: String,
    },
    RenamePeer {
        id: String,
        name: Option<String>,
    },
    Rename {
        name: String,
    },
    Discover,
    FindDevice {
        host: String,
    },
    UseSystemName,
    RequestAccess {
        id: String,
    },
    Call {
        host: String,
        request: RemoteRequest,
    },
}
