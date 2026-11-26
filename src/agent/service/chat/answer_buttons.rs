use super::conversation::Conversation;
use crate::protocol::ToolName;
use crate::protocol::{Entry, Target, ToolRequest};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::HashSet;
use std::io;

impl Conversation {
    pub(super) fn show_buttons(&mut self, call: &Value, only_call: bool) -> io::Result<bool> {
        let call_id = call["call_id"]
            .as_str()
            .ok_or_else(|| io::Error::other("Missing button call ID"))?;
        let arguments = ButtonQuestion::parse(call, only_call);
        let question = match arguments {
            Ok(question) => question,
            Err(error) => {
                self.input_list.push(json!({"type":"function_call_output","call_id":call_id,"output":error.to_string()}));
                return Ok(false);
            }
        };
        let mut entry = Entry::text("Tool", "");
        entry.request = Some(ToolRequest {
            owner: String::new(),
            host: String::new(),
            id: uuid::Uuid::new_v4().to_string(),
            call_id: call_id.into(),
            tool: json!({"tool":ToolName::ShowButtons, "question":question.question, "buttons":question.buttons}),
            status: "waiting".into(),
            finished: false,
        });
        self.entry_list.push(entry);
        self.status = "Ready".into();
        Ok(true)
    }

    pub(super) fn select_button(
        &mut self,
        id: &str,
        label: &str,
        sender: &Target,
    ) -> io::Result<bool> {
        let entry = self
            .entry_list
            .iter_mut()
            .find(|entry| {
                entry
                    .request
                    .as_ref()
                    .is_some_and(|request| request.id == id && request.is_button_question())
            })
            .ok_or_else(|| io::Error::other("Question is no longer available"))?;
        let request = entry.request.as_mut().unwrap();
        if request.finished {
            if request.status == "answered" && entry.text == label {
                return Ok(false);
            }
            return Err(io::Error::other("This question is already closed"));
        }
        if !request.tool["buttons"]
            .as_array()
            .is_some_and(|buttons| buttons.iter().any(|button| button == label))
        {
            return Err(io::Error::other("Choose one of the displayed answers"));
        }
        request.finished = true;
        request.status = "answered".into();
        entry.text = label.into();
        entry.sender = Some(sender.clone());
        let output = json!({"answer":label, "sender":sender});
        self.input_list.push(json!({"type":"function_call_output", "call_id":request.call_id, "output":output.to_string()}));
        self.status = "Running".into();
        Ok(true)
    }

    pub(super) fn skip_button_questions(&mut self) {
        for entry in &mut self.entry_list {
            if let Some(request) = &mut entry.request
                && request.is_button_question()
                && !request.finished
            {
                request.finished = true;
                request.status = "skipped".into();
                self.input_list.push(
                    json!({"type":"function_call_output","call_id":request.call_id,
                    "output":"The user sent a chat message instead of choosing a button."}),
                );
            }
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ButtonQuestion {
    question: String,
    buttons: Vec<String>,
}

impl ButtonQuestion {
    fn parse(call: &Value, only_call: bool) -> io::Result<Self> {
        if !only_call {
            return Err(io::Error::other(
                "Ask one button question in its own tool call",
            ));
        }
        let text = call["arguments"].as_str().unwrap_or("");
        let question: Self = serde_json::from_str(text)?;
        if question.question.trim().is_empty() || question.question.chars().count() > 2000 {
            return Err(io::Error::other(
                "Include a question of at most 2000 characters",
            ));
        }
        let mut seen = HashSet::new();
        if !(1..=12).contains(&question.buttons.len())
            || question.buttons.iter().any(|label| {
                label.trim().is_empty()
                    || label.chars().count() > 160
                    || label.chars().any(char::is_control)
                    || !seen.insert(label.trim())
            })
        {
            return Err(io::Error::other(
                "Include 1–12 distinct button labels of at most 160 characters each",
            ));
        }
        Ok(question)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_questions_return_errors_and_typed_messages_close_pending_buttons() {
        let mut conversation = Conversation::default();
        let mut call = json!({
            "name":"show_buttons","call_id":"first",
            "arguments":json!({"question":"Pick one","buttons":["A","A"]}).to_string()
        });
        assert!(!conversation.show_buttons(&call, true).unwrap());
        assert!(conversation.entry_list.is_empty());
        assert_eq!(conversation.input_list[0]["call_id"], "first");

        call["call_id"] = json!("second");
        call["arguments"] = json!(json!({"question":"Pick one","buttons":["A","B"]}).to_string());
        assert!(conversation.show_buttons(&call, true).unwrap());
        conversation.skip_button_questions();
        let request = conversation.entry_list[0].request.as_ref().unwrap();
        assert_eq!(request.status, "skipped");
        assert!(request.finished);
        assert_eq!(conversation.input_list[1]["call_id"], "second");
    }
}
