use super::tool_schema::tool_schema;
use crate::protocol::{ModelSettings, Target};
use serde_json::{Value, json};

pub(super) fn model_request(
    settings: &ModelSettings,
    input_list: &[Value],
    device_list: &[Value],
    host: &Target,
) -> Value {
    let state = json!({
        "available_devices": device_list,
        "loop_host": {"device_id": host.id, "name": host.name},
    });
    let state_json = serde_json::to_string_pretty(&state).expect("device state is JSON");
    let instructions = format!(
        "{}\n## State\n\n{state_json}",
        include_str!("instructions.txt")
    );

    let mut request = json!({
        "model": settings.model,
        "store": false,
        "stream": true,
        "include": ["reasoning.encrypted_content"],
        "parallel_tool_calls": false,
        "instructions": instructions,
        "input": input_list,
        "tools": tool_schema(),
    });
    super::search::trim_legacy_results(request["input"].as_array_mut().unwrap());
    if let Some(effort) = &settings.reasoning_effort {
        request["reasoning"] = json!({"effort": effort});
    }
    request
}

pub(super) fn attach_captures(
    request: &mut Value,
    directory: &std::path::Path,
) -> std::io::Result<()> {
    use base64::Engine;
    use std::io;
    for item in request["input"].as_array_mut().unwrap() {
        if let Some(content) = item.get_mut("content").and_then(Value::as_array_mut) {
            for part in content {
                if part["type"] == "input_image"
                    && let Some(id) = part["capture_id"].as_str()
                {
                    let id = uuid::Uuid::parse_str(id).map_err(io::Error::other)?;
                    let bytes = match std::fs::read(directory.join(format!("{id}.jpg"))) {
                        Ok(bytes) => bytes,
                        Err(error) if error.kind() == io::ErrorKind::NotFound => {
                            *part = json!({"type":"input_text", "text":format!("The saved screenshot for request {id} is unavailable.")});
                            continue;
                        }
                        Err(error) => return Err(error),
                    };
                    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
                    *part = json!({"type":"input_image", "image_url":format!("data:image/jpeg;base64,{encoded}"), "detail":"high"});
                }
            }
        }
    }
    Ok(())
}

pub(super) fn model_device(target: &Target, info: std::io::Result<Value>) -> Value {
    let details = info.as_ref().ok();
    json!({
        "device_id": target.id,
        "name": target.name,
        "tools": details.map(|value| &value["tool_list"]),
        "unavailable_tools": details.map(|value| &value["unavailable_tools"]),
        "error": info.err().map(|error| error.to_string()),
    })
}

#[cfg(test)]
#[path = "snapshots/openai_request.rs"]
mod openai_request;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_copy_resolves_the_local_capture_reference() {
        let directory = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir(&directory).unwrap();
        let id = uuid::Uuid::new_v4().to_string();
        std::fs::write(directory.join(format!("{id}.jpg")), b"test").unwrap();
        let history =
            json!({"input":[{"role":"user","content":[{"type":"input_image","capture_id":id}]}]});
        let mut request = history.clone();
        attach_captures(&mut request, &directory).unwrap();
        assert_eq!(
            request["input"][0]["content"][0]["image_url"],
            "data:image/jpeg;base64,dGVzdA=="
        );
        assert!(history["input"][0]["content"][0].get("image_url").is_none());
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn turn_settings_are_independent_of_later_selections() {
        let mut next_turn = ModelSettings {
            model: "first".into(),
            reasoning_effort: Some("high".into()),
        };
        let active_turn = next_turn.clone();
        next_turn.model = "second".into();
        next_turn.reasoning_effort = None;
        let host = Target {
            id: "service".into(),
            name: "Agent service".into(),
        };
        let input_list = vec![json!({"role":"user", "content":"hello"})];

        let active_request = model_request(&active_turn, &input_list, &[], &host);
        assert_eq!(active_request["model"], "first");
        assert_eq!(active_request["reasoning"]["effort"], "high");
        assert_eq!(active_request["input"], json!(input_list));

        let next_request = model_request(&next_turn, &input_list, &[], &host);
        assert_eq!(next_request["model"], "second");
        assert!(next_request.get("reasoning").is_none());
    }
}
