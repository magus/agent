use crate::devices::file_transfer::StreamRequest;
use crate::devices::tool_store::Tool;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::io;

/// Marks a connection that stays open for tool requests.
pub(in crate::devices) const LINK_MARKER: u8 = b'L';

/// What the service asks a Mac to do.
#[derive(Deserialize, Serialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub(in crate::devices) enum LinkRequest {
    Info,
    /// Starts the call, or finds it when the Mac already has it.
    Start {
        call: String,
        tool: Tool,
        wait_ms: u64,
    },
    Check {
        call: String,
        wait_ms: u64,
    },
    Cancel {
        call: String,
    },
    OpenTransfer {
        transfer: u64,
        request: StreamRequest,
    },
    ReadTransfer {
        transfer: u64,
        size: usize,
    },
    /// The bytes follow the header.
    WriteTransfer {
        transfer: u64,
    },
    CloseTransfer {
        transfer: u64,
    },
}

#[derive(Deserialize, Serialize)]
pub(super) struct RequestHeader<Request> {
    pub id: u64,
    pub request: Request,
}

#[derive(Deserialize, Serialize)]
pub(super) struct ReplyHeader {
    pub id: u64,
    pub result: Value,
    pub error: Option<String>,
}

/// One message holds the header's length, the header as JSON, then any raw bytes.
pub(super) fn encode(header: &impl Serialize, bytes: &[u8]) -> io::Result<Vec<u8>> {
    let header = serde_json::to_vec(header)?;
    let mut message = Vec::with_capacity(4 + header.len() + bytes.len());
    message.extend_from_slice(&(header.len() as u32).to_be_bytes());
    message.extend_from_slice(&header);
    message.extend_from_slice(bytes);
    Ok(message)
}

pub(super) fn decode<Header: DeserializeOwned>(message: &[u8]) -> io::Result<(Header, &[u8])> {
    let invalid = || io::Error::new(io::ErrorKind::InvalidData, "Incomplete link message");
    let (size, rest) = message.split_first_chunk::<4>().ok_or_else(invalid)?;
    let (header, bytes) = rest
        .split_at_checked(u32::from_be_bytes(*size) as usize)
        .ok_or_else(invalid)?;
    Ok((serde_json::from_slice(header)?, bytes))
}
