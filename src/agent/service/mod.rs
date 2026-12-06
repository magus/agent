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
#[path = "../../../tests/apple/build.rs"]
mod test_build;

#[cfg(test)]
#[path = "../../../tests/apple/mac/mac.rs"]
mod mac;

#[cfg(test)]
#[path = "../../../tests/apple/iphone/simulator.rs"]
mod simulator;

#[cfg(test)]
#[path = "../../../tests/ui/screen_gallery/screen_gallery.rs"]
mod screen_gallery;
