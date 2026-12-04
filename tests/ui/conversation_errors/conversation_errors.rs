use crate::protocol::{ConversationView, Entry, ServiceRequest};
use crate::service::{desktop_lock::exclusive_desktop, mac::Mac};
use std::io;

#[test]
fn chat_error() -> io::Result<()> {
    let _desktop = exclusive_desktop();
    let message = "Couldn’t load conversations.\nThe connection closed before the service finished sending the conversation list. Try connecting again.";
    let mac = Mac::scenario(
        |_| vec![Entry::text("Agent", "Ready")],
        move |request| {
            if matches!(request.operation, ServiceRequest::Create { .. }) {
                return Err(io::Error::other(message));
            }
            Ok(None)
        },
    )?;
    mac.check(&["chat_error", message])
}

#[test]
fn conversation_error() -> io::Result<()> {
    use std::sync::{Mutex, mpsc};
    use std::time::Duration;
    let _desktop = exclusive_desktop();
    let (started, pending) = mpsc::channel();
    let (release, waiting) = mpsc::channel();
    let waiting = Mutex::new(waiting);
    let mac = Mac::with_conversation(
        |_| ConversationView {
            entry_list: vec![Entry::text("Agent", "First reply")],
            status: "Running".into(),
            ..Default::default()
        },
        move |request| {
            if let ServiceRequest::Stop { id } = request.operation {
                assert_eq!(id, request.chat_id);
                started.send(()).unwrap();
                waiting
                    .lock()
                    .unwrap()
                    .recv_timeout(Duration::from_secs(15))
                    .map_err(io::Error::other)?;
                return Err(io::Error::other("Couldn’t stop the response."));
            }
            Ok(None)
        },
    )?;
    mac.check(&["stop"])?;
    pending
        .recv_timeout(Duration::from_secs(10))
        .map_err(io::Error::other)?;
    mac.check(&["select", "Second chat"])?;
    release.send(()).unwrap();
    mac.check(&["read_without_error", "Second chat reply"])?;
    mac.check(&["select", "Example chat"])?;
    mac.check(&["read", "Couldn’t stop the response."])?;
    // Once the error is visible in its own chat, check the other chat again.
    mac.check(&["select", "Second chat"])?;
    mac.check(&["read_without_error", "Second chat reply"])?;
    mac.check(&["select", "Example chat"])?;
    mac.check(&["stop"])?;
    pending
        .recv_timeout(Duration::from_secs(10))
        .map_err(io::Error::other)?;
    mac.check(&["switch_workspace", &mac.workspaces.other])?;
    release.send(()).unwrap();
    mac.check(&["workspace_closed", "Second chat reply"])?;
    mac.check(&["read_without_error", "Second chat reply"])?;
    mac.check(&["switch_workspace", &mac.workspaces.first])?;
    mac.check(&["read_without_error", "First reply"])?;
    Ok(())
}
