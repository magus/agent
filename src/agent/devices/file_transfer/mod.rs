#[cfg(not(target_os = "ios"))]
mod copy_files;
#[cfg(not(target_os = "ios"))]
mod copy_request;
mod manifest;
mod serve_transfer;
mod staging;
mod stream;
mod stream_request;

#[cfg(test)]
mod tests;

#[cfg(not(target_os = "ios"))]
pub(super) use copy_files::{Channel, copy_files};
#[cfg(not(target_os = "ios"))]
pub(crate) use copy_request::{CopyRequest, Endpoint};
pub(super) use serve_transfer::{FilePlace, serve_transfer};
pub(super) use stream_request::StreamRequest;
