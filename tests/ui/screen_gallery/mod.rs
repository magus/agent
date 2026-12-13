mod gallery_test;
mod runners;

#[path = "core/capture/check_entry_captures.rs"]
mod check_entry_captures;
#[path = "core/compare/compare.rs"]
mod compare;
#[path = "core/capture/copy_captures.rs"]
mod copy_captures;
#[path = "core/capture/gallery_index.rs"]
mod gallery_index;
#[path = "core/capture/sections.rs"]
mod sections;

#[path = "core/service/isolated_service.rs"]
mod isolated_service;
#[path = "core/service/workspace_id.rs"]
mod workspace_id;

#[path = "core/runner/context.rs"]
mod context;
#[path = "core/runner/device.rs"]
mod device;
#[path = "core/runner/runner.rs"]
mod runner;
#[path = "core/runner/temp_dir.rs"]
mod temp_dir;

#[path = "screens/agent/join_workspace/mod.rs"]
mod join_workspace;
#[path = "screens/agent/secret_key/mod.rs"]
mod secret_key;
#[path = "screens/agent/welcome/mod.rs"]
mod welcome;
#[path = "screens/agent/workspace/mod.rs"]
mod workspace;

use workspace_id::GALLERY_WORKSPACE_ID;
