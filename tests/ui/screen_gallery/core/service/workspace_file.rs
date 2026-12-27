use serde_json::Value;
use std::path::{Path, PathBuf};
use std::{fs, io};

/// Seeds a workspace as the service would save it.
pub(super) fn save_workspace(directory: &Path, id: &str, mut workspace: Value) -> io::Result<()> {
    workspace["chatgpt_host_id"] = "urn:uuid:test".into();
    let path = workspace_file(directory, id);
    fs::create_dir_all(path.parent().unwrap())?;
    fs::write(path, serde_json::to_vec(&workspace)?)
}

pub(super) fn saved_workspace(directory: &Path, id: &str) -> io::Result<Value> {
    Ok(serde_json::from_slice(&fs::read(workspace_file(
        directory, id,
    ))?)?)
}

fn workspace_file(directory: &Path, id: &str) -> PathBuf {
    directory.join("workspaces").join(id).join("workspace.json")
}
