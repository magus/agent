use super::{model_device, model_request};
use crate::devices::device_tools::DeviceTools;
use crate::protocol::{ModelSettings, Target};
use crate::service::chat::conversation::Conversation;
use serde_json::{Value, json};
use std::fmt::Write;
use std::path::Path;

#[test]
fn openai_request_matches_snapshot() {
    let mut conversation = Conversation::default();
    let sender = Target {
        id: "39fa2baf35fd94be8a8ef83a06cbafa6c4cb3e4588646651e705acc0aeb0f276".into(),
        name: "iPhone 17 Pro".into(),
    };
    conversation.add_user_message(
        sender,
        "ace79e2a-dbe1-4fd6-aca5-758b691eae91".into(),
        "Hello",
    );

    let host = Target {
        id: "0da2262eccc2de2a203f3c990b046fe9e806ac319140d81217755a16ecfecf93".into(),
        name: "Agent service".into(),
    };
    let device_list = [
        Target {
            id: "c80f41ab3eaaa97bafe484858f5d7c66efa2cdc26b2bf3ba568a3ec73692527c".into(),
            name: "noah-macbook-pro-m5".into(),
        },
        Target {
            id: "eec7f69e43ddead10fc86ba53b96eba2d7e47b09ac7f75fff172bc70cb6c00d0".into(),
            name: "Joah’s Mac mini".into(),
        },
    ]
    .map(|target| {
        let tools = DeviceTools::execution_device(Ok(()));
        model_device(&target, Ok(json!(tools)))
    });
    let settings = ModelSettings {
        model: "gpt-6.2-astra".into(),
        reasoning_effort: Some("medium".into()),
    };

    let request = model_request(&settings, &conversation.input_list, &device_list, &host);
    let json = serde_json::to_string_pretty(&request).unwrap() + "\n";
    let markdown = render_markdown(request);
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/agent/service/chat/snapshots");

    for (extension, contents) in [("json", json), ("md", markdown)] {
        let path = directory.join(format!("openai_request.{extension}"));
        if std::env::var("UPDATE_OPENAI_REQUEST_SNAPSHOT").as_deref() == Ok("1") {
            std::fs::write(&path, &contents).unwrap();
        }
        let expected = std::fs::read_to_string(&path).unwrap();
        assert_eq!(contents, expected, "Snapshot differs: {}", path.display());
    }
}

fn render_markdown(mut request: Value) -> String {
    let fields = request.as_object_mut().unwrap();
    let instructions = fields.remove("instructions").unwrap();
    let input_list = fields.remove("input").unwrap();
    let tool_list = fields.remove("tools").unwrap();

    let mut page = String::from("# [`openai_request.json`](openai_request.json)\n");
    let settings = serde_json::to_string_pretty(fields).unwrap();
    writeln!(page, "\n## settings\n\n```json\n{settings}\n```").unwrap();
    writeln!(
        page,
        "\n## `instructions`\n\n````text\n{}\n````",
        instructions.as_str().unwrap()
    )
    .unwrap();
    writeln!(page, "\n## `input`").unwrap();
    for (index, message) in input_list.as_array().unwrap().iter().enumerate() {
        let role = message["role"].as_str().unwrap();
        let content = message["content"].as_str().unwrap();
        let number = index + 1;
        writeln!(
            page,
            "\n**[{number}] `{role}`**\n\n````text\n{content}\n````"
        )
        .unwrap();
    }

    writeln!(page, "\n## `tools`").unwrap();
    writeln!(
        page,
        "\nReturn types show the function call output sent back to the model."
    )
    .unwrap();
    for tool in tool_list.as_array().unwrap() {
        let name = tool["name"].as_str().unwrap();
        let description = tool["description"].as_str().unwrap();
        let mut definition_list = Vec::new();
        typescript_type(&tool["parameters"], "Args", &mut definition_list);
        let definitions = definition_list
            .into_iter()
            .map(|(name, fields)| format!("type {name} = {fields};"))
            .collect::<Vec<_>>()
            .join("\n\n");
        writeln!(page, "\n### `{name}`\n\n{description}").unwrap();
        writeln!(
            page,
            "\n```typescript\n{definitions}\n\nfunction {name}(args: Args): string;\n```"
        )
        .unwrap();
    }

    page
}

fn typescript_type(
    schema: &Value,
    type_name: &str,
    definition_list: &mut Vec<(String, String)>,
) -> String {
    if let Some(choices) = schema["enum"].as_array() {
        return choices
            .iter()
            .map(Value::to_string)
            .collect::<Vec<_>>()
            .join(" | ");
    }

    match schema["type"].as_str().unwrap() {
        "string" | "boolean" | "number" => schema["type"].as_str().unwrap().to_owned(),
        "integer" => "number".into(),
        "array" => {
            let item = typescript_type(&schema["items"], type_name, definition_list);
            format!("Array<{item}>")
        }
        "object" => {
            let type_name = match type_name {
                "Args" => "Args",
                "action" => "Action",
                "waypoint_list" => "Point",
                "key_list" => "Key",
                "source" | "destination" => "DevicePath",
                "filters" => "Filters",
                "image_settings" => "ImageSettings",
                "user_location" => "UserLocation",
                field => panic!("Choose a TypeScript type name for object field {field}"),
            };
            let mut fields = String::from("{\n");
            for (name, field) in schema["properties"].as_object().unwrap() {
                let required = schema["required"]
                    .as_array()
                    .is_some_and(|list| list.iter().any(|key| key == name));
                let optional = if required { "" } else { "?" };
                let field_type = typescript_type(field, name, definition_list);
                if let Some(description) = field["description"].as_str() {
                    writeln!(fields, "  // {description}").unwrap();
                }
                let mut limits = Vec::new();
                if field["type"] == "integer" {
                    limits.push("integer".into());
                }
                for key in ["minLength", "minItems", "maxItems", "minimum", "maximum"] {
                    if let Some(value) = field.get(key) {
                        limits.push(format!("{key}: {value}"));
                    }
                }
                write!(fields, "  {name}{optional}: {field_type};").unwrap();
                if !limits.is_empty() {
                    write!(fields, " // {}", limits.join(", ")).unwrap();
                }
                fields.push('\n');
            }
            fields.push('}');
            if let Some((_, existing)) = definition_list.iter().find(|(name, _)| name == type_name)
            {
                assert_eq!(existing, &fields, "Conflicting definitions for {type_name}");
            } else {
                definition_list.push((type_name.to_owned(), fields));
            }
            type_name.to_owned()
        }
        other => panic!("Unsupported tool parameter type {other}"),
    }
}
