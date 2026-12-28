//! The connection each Mac with Tool access keeps open to the workspace service.

mod heard_stream;
mod link_channel;
mod link_message;
mod mac_link;
mod mac_requests;
mod run_link;
mod service_link;
mod workspace_links;

pub(super) use heard_stream::HeardStream;
pub(super) use link_channel::LinkChannel;
pub(super) use link_message::{LINK_MARKER, LinkRequest};
pub(crate) use mac_link::keep_connected;
pub(super) use run_link::run_link;
pub(super) use service_link::{LinkAnswer, PendingAnswer, ServiceLink};
pub(super) use workspace_links::WorkspaceLinks;

#[cfg(test)]
mod linked_mac;

#[cfg(test)]
pub(crate) use linked_mac::LinkedMac;
