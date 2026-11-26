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
