use super::copy_request::{CopyRequest, Endpoint};
use super::manifest::Manifest;
use super::stream::{MANIFEST_LIMIT, copy_bytes};
use super::stream_request::StreamRequest;
use crate::devices::transport;
use serde_json::Value;
use std::io::{self, Read, Write};

pub(in crate::devices) trait Channel: Read + Write {}
impl<T: Read + Write> Channel for T {}

/// Copies through this device. Nothing appears at the destination until every byte has arrived.
///
/// Fails with `Interrupted` when the destination had everything but its answer was lost.
pub(in crate::devices) fn copy_files<'a>(
    request: &CopyRequest,
    open: impl Fn(&Endpoint, StreamRequest) -> io::Result<Box<dyn Channel + 'a>>,
    check: impl Fn() -> io::Result<()>,
) -> io::Result<Value> {
    check()?;
    let read = StreamRequest::Read {
        path: request.source.path.clone(),
    };
    let mut source = open(&request.source, read)?;
    let manifest: Manifest = serde_json::from_value(read_response(&mut source)?)?;
    let (size, file_count) = manifest.validate()?;
    check()?;
    let write = StreamRequest::Write {
        path: request.destination.path.clone(),
        overwrite: request.overwrite,
        manifest,
    };
    let mut destination = open(&request.destination, write)?;
    read_response(&mut destination)?;
    copy_bytes(&mut source, &mut destination, size, None, |_| check())?;
    let digest: String = transport::receive_limited(&mut source, 128)?;
    check()?;
    let sent = transport::send(&mut destination, &digest);
    let receipt = sent
        .and_then(|()| read_response(&mut destination))
        .map_err(|error| match error.kind() {
            io::ErrorKind::Other => error,
            _ => io::Error::new(
                io::ErrorKind::Interrupted,
                format!(
                    "The destination received everything, but its answer was lost ({error}). \
                     Check whether the copy is there."
                ),
            ),
        })?;
    if receipt["sha256"] != digest || receipt["size"] != size || receipt["file_count"] != file_count
    {
        return Err(io::Error::other(
            "Destination receipt does not match the transfer",
        ));
    }
    Ok(receipt)
}

fn read_response(channel: &mut impl Read) -> io::Result<Value> {
    let mut reply: Value = transport::receive_limited(channel, MANIFEST_LIMIT)?;
    if reply["ok"] != true {
        return Err(io::Error::other(
            reply["error"].as_str().unwrap_or("Transfer failed"),
        ));
    }
    Ok(reply["result"].take())
}
