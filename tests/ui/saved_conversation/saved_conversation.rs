use crate::service::ServiceStore;
use crate::service::chat::Conversation;
use crate::service::migrate_workspace::{Workspace, WorkspaceRegistry};

use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs;
use std::io;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::time::{Duration, Instant};
use uuid::Uuid;

#[test]
fn saved_conversation() -> io::Result<()> {
    // A short path also keeps the desktop helper's Unix socket within the macOS path limit.
    let root = Path::new("/tmp").join(format!("ag-{}", Uuid::new_v4().simple()));
    fs::DirBuilder::new().mode(0o700).create(&root)?;
    let session = Session(root);
    let home = &session.0;
    let service_dir = home.join("Library/Application Support/Agent/service");
    let secret = Uuid::new_v4().to_string();
    let picnic_id = seed_workspace(&service_dir, &secret)?;

    let executable = crate::service::test_build::mac_app().join("Contents/MacOS/agent");
    let _desktop = crate::service::desktop_lock::exclusive_desktop();
    let start = Instant::now();
    let endpoint = home.join("service.json");
    let launch = || {
        let mut command = Command::new("/usr/bin/sandbox-exec");
        command
            .args(["-f", "tests/apple/mac/loopback.sb"])
            .arg(&executable)
            .env("HOME", home)
            .env("CFFIXED_USER_HOME", home)
            .env("AGENT_LOCAL_WORKSPACE_SERVICE", &endpoint);
        command
    };

    let mut service = TestProcess(launch().arg("--service").spawn()?);
    let deadline = Instant::now() + Duration::from_secs(10);
    while !endpoint.is_file() {
        assert!(
            service.0.try_wait()?.is_none(),
            "The workspace service exited at startup"
        );
        assert!(
            Instant::now() < deadline,
            "The workspace service did not start"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    let app = TestProcess(launch().spawn()?);
    let result = Command::new("swift")
        .arg("tests/ui/saved_conversation/open_chat.swift")
        .arg(app.0.id().to_string())
        .arg(secret)
        .status()?;
    assert!(
        result.success(),
        "Could not open and read the saved conversation"
    );
    let selection_path = home.join("Library/Application Support/Agent/client/selection.json");
    let selection: Value = serde_json::from_slice(&fs::read(selection_path)?)?;
    assert_eq!(selection["conversation"], picnic_id);
    eprintln!(
        "Saved conversation took {:.2?} after build",
        start.elapsed()
    );
    Ok(())
}

fn seed_workspace(service: &Path, secret: &str) -> io::Result<String> {
    let workspace = Uuid::new_v4().to_string();
    let directory = service.join("workspaces").join(&workspace);
    let store = ServiceStore::load(directory)?;
    let picnic_id = Uuid::new_v4().to_string();
    let empty_id = Uuid::new_v4().to_string();
    let entries = serde_json::from_str(include_str!(
        "saved_conversation.conversation.entry_list.json"
    ))?;
    for (id, title, entry_list) in [
        (&picnic_id, "Picnic plans", entries),
        (&empty_id, "Empty chat", Vec::new()),
    ] {
        store.create("fixture", id, title)?;
        let chat = store.conversation_dir(id)?;
        let conversation = Conversation {
            id: id.clone(),
            entry_list,
            status: "Done".into(),
            ..Default::default()
        };
        conversation.save(&chat)?;
    }

    let workspace_record = Workspace {
        recovery_verifier: format!("{:x}", Sha256::digest(secret.as_bytes())),
        ..Default::default()
    };
    let registry = WorkspaceRegistry {
        workspace_by_id: [(workspace, workspace_record)].into(),
        ..Default::default()
    };
    fs::write(
        service.join("workspaces.json"),
        serde_json::to_vec(&registry)?,
    )?;
    Ok(picnic_id)
}

struct TestProcess(Child);

impl Drop for TestProcess {
    fn drop(&mut self) {
        // The packaged desktop helper already watches the app and exits with its parent.
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

struct Session(PathBuf);

impl Drop for Session {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.0) {
            if std::thread::panicking() {
                eprintln!("Could not remove {}: {error}", self.0.display());
            } else {
                panic!("Could not remove {}: {error}", self.0.display());
            }
        }
    }
}
