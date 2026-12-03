use super::{
    ServiceStore, central_service::CentralService, chat::Conversation, chatgpt::ChatGptClient,
    simulator::Simulator,
};
use crate::devices::{ToolConnection, loopback_workspace_service};
use serde_json::json;
use std::{fs, io, sync::Arc};
use uuid::Uuid;

#[test]
fn send_without_command_devices() -> io::Result<()> {
    let simulator = Simulator::new("SendMessage");
    let home = simulator.home("com.iamnoah.agent");

    let directory = home.join("service");
    let device = loopback_workspace_service(directory.clone());
    let endpoint = device.workspace_device()?;
    let workspace = Uuid::new_v4().to_string();
    let store = Arc::new(ServiceStore::load(directory.clone())?);
    let client = ChatGptClient::new_workspace(&directory, &workspace)?;
    let service = Arc::new(CentralService::new(
        store.clone(),
        Arc::new(client),
        ToolConnection::new(device.clone()),
    ));
    let handler = Arc::downgrade(&service);

    let selection = json!({"host": format!("{}/{}", endpoint.id(), workspace), "conversation": ""});
    let client_directory = home.join("Library/Application Support/Agent/client");
    fs::create_dir_all(&client_directory)?;
    fs::write(
        client_directory.join("selection.json"),
        serde_json::to_vec(&selection)?,
    )?;
    fs::write(home.join("service.json"), serde_json::to_vec(&endpoint)?)?;

    *device.service_handler.lock().unwrap() = Some(Arc::new(move |sender, request| {
        if request["workspace_action"] == "memberships" {
            return Ok(json!({"workspace_list": [workspace]}));
        }
        if request["workspace_id"] != workspace {
            return Err(io::Error::other("Wrong workspace"));
        }
        let service = handler
            .upgrade()
            .ok_or_else(|| io::Error::other("Test service stopped"))?;
        service.handle(sender, request["request"].clone())
    }));

    simulator.launch();
    assert!(simulator.check("SendMessage", None));

    let record_list = store.conversation_list();
    let [record] = record_list.as_slice() else {
        panic!("Expected one new conversation")
    };
    let conversation = Conversation::load(&store.conversation_dir(&record.id)?)?;
    let prompt_list: Vec<_> = conversation
        .entry_list
        .iter()
        .filter(|entry| entry.role == "You")
        .map(|entry| entry.text.as_str())
        .collect();
    assert_eq!(prompt_list, ["hello test"]);
    Ok(())
}
