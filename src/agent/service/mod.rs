mod central_login;
mod central_service;
mod chat;
mod chatgpt;
mod conversation_json;
mod default_workspace_name;
mod device_request;
mod install;
mod run;
mod search_sources;
mod service_store;
mod workspace_registry;
mod workspace_service;

pub use device_request::device_request;
pub use install::install;
pub use run::run;

pub(crate) use service_store::ServiceStore;

#[cfg(test)]
#[path = "../../../tests/ui/vm/guest_app_paths.rs"]
mod guest_app_paths;

#[cfg(test)]
#[path = "../../../tests/apple/mac/mac.rs"]
mod mac;

#[cfg(test)]
#[path = "../../../tests/apple/iphone/simulator.rs"]
mod simulator;

#[cfg(test)]
#[path = "../../../tests/ui/screen_gallery/mod.rs"]
mod screen_gallery;
