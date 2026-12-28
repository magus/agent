use std::io;
use std::sync::Arc;

/// Runs `send` only while the device may be used, so access cannot be removed between the two.
pub(crate) type SendWithAccess =
    dyn Fn(&str, &mut dyn FnMut() -> io::Result<()>) -> io::Result<()> + Send + Sync;

/// A chat or client that calls tools.
#[derive(Clone)]
pub(crate) struct ToolCaller {
    /// Handles work only for the caller that made them.
    pub id: String,
    pub send_with_access: Arc<SendWithAccess>,
    /// Chats can also copy to and from the workspace's own transfers folder, named "local".
    pub uses_transfers: bool,
}
