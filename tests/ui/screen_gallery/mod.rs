mod gallery_test;
mod runners;

#[path = "core/compare/compare.rs"]
mod compare;
#[path = "core/capture/copy_captures.rs"]
mod copy_captures;
#[path = "core/capture/gallery_index.rs"]
mod gallery_index;
#[path = "core/capture/sections.rs"]
mod sections;
#[path = "core/capture/verify_captures.rs"]
mod verify_captures;

#[path = "core/service/copied_key_verifier.rs"]
mod copied_key_verifier;
#[path = "core/service/isolated_service.rs"]
mod isolated_service;
#[path = "core/service/wait_for_check.rs"]
mod wait_for_check;
#[path = "core/service/workspace_file.rs"]
mod workspace_file;
#[path = "core/service/workspace_id.rs"]
mod workspace_id;

#[path = "core/runner/context.rs"]
mod context;
#[path = "core/runner/device.rs"]
mod device;
#[path = "core/runner/runner.rs"]
mod runner;

#[path = "screens/agent/clients/mod.rs"]
mod clients;
#[path = "screens/agent/devices/mod.rs"]
mod devices;
#[path = "screens/agent/join_workspace/mod.rs"]
mod join_workspace;
#[path = "screens/agent/secret_key/mod.rs"]
mod secret_key;
#[path = "screens/agent/welcome/mod.rs"]
mod welcome;
#[path = "screens/agent/workspace/mod.rs"]
mod workspace;
#[path = "screens/agent/workspace_settings/mod.rs"]
mod workspace_settings;
#[path = "screens/agent/workspaces/mod.rs"]
mod workspaces;

use crate::core::temp_dir;
use workspace_id::GALLERY_WORKSPACE_ID;
