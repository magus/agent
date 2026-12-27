use super::service_store::save_bytes;
use super::workspace_registry::{Workspace, WorkspaceRegistry};
use std::fs::{self, DirBuilder};
use std::io;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};

/// Each workspace is one folder, so deleting the folder deletes the workspace.
pub(super) struct WorkspaceFiles {
    directory: PathBuf,
}

impl WorkspaceFiles {
    pub fn new(service_directory: &Path) -> Self {
        Self {
            directory: service_directory.join("workspaces"),
        }
    }

    pub fn folder(&self, id: &str) -> PathBuf {
        self.directory.join(id)
    }

    fn file(&self, id: &str) -> PathBuf {
        self.folder(id).join("workspace.json")
    }

    pub fn exists(&self, id: &str) -> io::Result<bool> {
        self.file(id).try_exists()
    }

    pub fn load(&self) -> io::Result<WorkspaceRegistry> {
        let mut registry = WorkspaceRegistry::default();
        let entries = match fs::read_dir(&self.directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(registry),
            Err(error) => return Err(error),
        };
        for entry in entries {
            // Finder can add its own files here.
            let Ok(id) = entry?.file_name().into_string() else {
                continue;
            };
            if uuid::Uuid::parse_str(&id).is_err() || !self.exists(&id)? {
                continue;
            }
            let workspace = self.read(&id).map_err(|error| {
                io::Error::other(format!("Could not read workspace {id}: {error}"))
            })?;
            registry.workspace_by_id.insert(id, workspace);
        }
        Ok(registry)
    }

    fn read(&self, id: &str) -> io::Result<Workspace> {
        Ok(serde_json::from_slice(&fs::read(self.file(id))?)?)
    }

    pub fn create(&self, id: &str, workspace: &Workspace) -> io::Result<()> {
        DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(self.folder(id))?;
        self.save(id, workspace)
    }

    /// Fails when the folder is gone, so a late save cannot bring back a deleted workspace.
    pub fn save(&self, id: &str, workspace: &Workspace) -> io::Result<()> {
        save_bytes(&self.file(id), &serde_json::to_vec_pretty(workspace)?)
    }
}
