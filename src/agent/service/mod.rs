mod central_login;
mod central_service;
mod chat;
mod chatgpt;
mod conversation_json;
mod install;
mod migrate_workspace;
mod run;
mod search_sources;
mod service_store;
mod workspace_service;

pub(crate) use install::install;
pub(crate) use migrate_workspace::migrate_workspace;
pub(crate) use run::run;

pub(crate) use service_store::ServiceStore;

#[cfg(test)]
#[path = "../../../tests/saved_conversation/saved_conversation.rs"]
mod saved_conversation_test;

#[cfg(test)]
#[path = "../../../tests/apple/build.rs"]
mod test_build;

#[cfg(test)]
#[path = "../../../tests/apple/desktop.rs"]
mod desktop;

#[cfg(test)]
#[path = "../../../tests/apple/mac_ui.rs"]
mod mac_ui;

#[cfg(test)]
#[path = "../../../tests/apple/mock_service.rs"]
mod mock_service;

#[cfg(test)]
#[path = "../../../tests/apple/simulator.rs"]
mod simulator;

#[cfg(test)]
#[path = "../../../tests/ui/screen_gallery/mod.rs"]
mod screen_gallery;

#[cfg(test)]
#[path = "../../../tests/ui/send_message/send_message.rs"]
mod send_message;
