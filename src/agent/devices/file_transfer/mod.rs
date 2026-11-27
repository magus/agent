#[cfg(not(target_os = "ios"))]
mod copy_request;
mod manifest;
mod staging;
mod stream;
mod stream_request;

#[cfg(test)]
mod tests;

#[cfg(not(target_os = "ios"))]
pub(crate) use copy_request::{CopyRequest, Endpoint};
pub(super) use manifest::Manifest;
#[cfg(not(target_os = "ios"))]
pub(super) use stream::copy_bytes;
pub(super) use stream::{MANIFEST_LIMIT, receive_files, send_files};
pub(super) use stream_request::StreamRequest;
