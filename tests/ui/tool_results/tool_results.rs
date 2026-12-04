use crate::protocol::{Entry, ServiceRequest, ToolRequest};
use crate::service::{desktop_lock::shared_desktop, mac::Mac};
use serde_json::{Value, json};
use std::io;

#[test]
fn copy_receipt() -> io::Result<()> {
    let _desktop = shared_desktop();
    let mac = Mac::scenario(
        |_| {
            vec![tool_entry(
                "SHA-256 verified",
                "phone",
                json!({
                    "tool":"copy","source":{"device":"Mac","path":"/example.txt"},
                    "destination":{"device":"phone","path":"/copied.txt"}
                }),
                true,
            )]
        },
        |_| Ok(None),
    )?;
    mac.check(&[
        "press_read",
        "Copy example.txt, phone, completed",
        "SHA-256 verified",
    ])
}

#[test]
fn answer_buttons() -> io::Result<()> {
    let _desktop = shared_desktop();
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    };
    let answered = Arc::new(AtomicBool::new(false));
    let state = answered.clone();
    let mac = Mac::scenario(
        move |_| {
            let finished = state.load(Ordering::SeqCst);
            let mut entries = vec![tool_entry(
                "",
                "",
                json!({
                    "tool":"show_buttons","question":"When should we meet?","buttons":["Morning","Afternoon"]
                }),
                finished,
            )];
            if finished {
                entries.push(Entry::text("You", "Selection received"));
            }
            entries
        },
        move |request| {
            if let ServiceRequest::Answer {
                id,
                request_id,
                label,
            } = request.operation
            {
                assert_eq!(id, request.chat_id);
                assert_eq!(request_id, "q1");
                assert_eq!(label, "Afternoon");
                answered.store(true, Ordering::SeqCst);
                return Ok(Some(json!({"accepted":true})));
            }
            Ok(None)
        },
    )?;
    mac.check(&["press_read", "Afternoon", "Selection received"])
}

fn tool_entry(text: &str, host: &str, tool: Value, finished: bool) -> Entry {
    let mut entry = Entry::text("Tool", text);
    entry.request = Some(ToolRequest {
        owner: String::new(),
        id: "q1".into(),
        call_id: "call".into(),
        host: host.into(),
        tool,
        status: if finished { "completed" } else { "waiting" }.into(),
        finished,
    });
    entry
}
