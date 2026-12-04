use super::mock_workspace_service::Request;
use crate::protocol::{ConversationView, Entry, ServiceRequest, Target, ToolRequest};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use std::io;

pub(super) fn empty(_: &Target) -> ConversationView {
    ConversationView::default()
}

pub(super) fn saved(_: &Target) -> ConversationView {
    ConversationView {
        entry_list: vec![
            Entry::text("You", "Where are the notes?"),
            Entry::text("Agent", "The notes are ready."),
        ],
        ..Default::default()
    }
}

pub(super) fn respond(request: Request<'_>) -> io::Result<Option<Value>> {
    if matches!(request.operation, ServiceRequest::Create { .. }) {
        return Err(io::Error::other("Couldn’t create the conversation."));
    }
    let ServiceRequest::Get {
        id,
        known_image_list,
    } = request.operation
    else {
        return Ok(None);
    };
    if id == request.chat_id {
        return Ok(None);
    }
    let image = "235e171b-9f94-47e2-a8e4-06998b16418d.jpg";
    let mut capture = entry(
        "capture",
        json!({"tool":"computer","action":{"operation":"capture"}}),
        true,
    );
    capture.image = Some(image.into());
    let choice = entry(
        "choice",
        json!({"tool":"show_buttons","question":"Where should I save it?","buttons":["Documents","Downloads"]}),
        false,
    );
    let view = ConversationView {
        id: id.clone(),
        entry_list: vec![Entry::text("Agent", "Second chat reply"), capture, choice],
        ..Default::default()
    };
    let mut images = std::collections::HashMap::new();
    if !known_image_list.iter().any(|known| known == image) {
        images.insert(
            image.to_owned(),
            STANDARD.encode(include_bytes!("screenshot.jpg")),
        );
    }
    Ok(Some(serde_json::to_value(
        crate::protocol::ConversationResponse {
            conversation: view,
            record: request.second.clone(),
            revision: 1,
            running: false,
            image_by_id: images,
            target_list: vec![],
        },
    )?))
}

fn entry(id: &str, tool: Value, finished: bool) -> Entry {
    let mut entry = Entry::text("Tool", "");
    entry.request = Some(ToolRequest {
        owner: String::new(),
        id: id.into(),
        call_id: id.into(),
        host: "Mac mini".into(),
        tool,
        status: if finished { "completed" } else { "waiting" }.into(),
        finished,
    });
    entry
}

pub(super) fn markdown(_: &Target) -> ConversationView {
    ConversationView {
        entry_list: vec![Entry::text(
            "Agent",
            include_str!("../../screens/conversations/read_formatted_markdown/message.md")
                .trim_end(),
        )],
        ..Default::default()
    }
}
