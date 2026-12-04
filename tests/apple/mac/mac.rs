use super::{mock_workspace_service::Request, test_build};
use crate::protocol::{ConversationView, Entry, Target};
use serde_json::Value;
use std::fs;
use std::io;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::OnceLock;
use uuid::Uuid;

pub(super) struct Home(pub(super) PathBuf);

impl Home {
    pub(super) fn new() -> io::Result<Self> {
        let path = Path::new("/tmp").join(format!("ag-{}", Uuid::new_v4().simple()));
        fs::DirBuilder::new().mode(0o700).create(&path)?;
        Ok(Self(path))
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) struct Mac {
    process: Child,
    pub(super) workspaces: super::mock_workspace_service::Workspaces,
    _home: Home,
    started: std::time::Instant,
}

impl Mac {
    pub(super) fn with_reply(reply: &str) -> io::Result<Self> {
        let reply = reply.to_owned();
        Self::scenario(move |_| vec![Entry::text("Agent", &reply)], |_| Ok(None))
    }

    pub(super) fn scenario(
        entries: impl Fn(&Target) -> Vec<Entry> + Send + Sync + 'static,
        respond: impl Fn(Request<'_>) -> io::Result<Option<Value>> + Send + Sync + 'static,
    ) -> io::Result<Self> {
        Self::with_conversation(
            move |sender| ConversationView {
                entry_list: entries(sender),
                status: "Done".into(),
                ..Default::default()
            },
            respond,
        )
    }

    pub(super) fn with_conversation(
        view: impl Fn(&Target) -> ConversationView + Send + Sync + 'static,
        respond: impl Fn(Request<'_>) -> io::Result<Option<Value>> + Send + Sync + 'static,
    ) -> io::Result<Self> {
        let home = Home::new()?;
        let workspaces = super::mock_workspace_service::start(&home.0, view, respond)?;
        let mut mac = Self::launch(home)?;
        mac.workspaces = workspaces;
        Ok(mac)
    }

    pub(super) fn launch(home: Home) -> io::Result<Self> {
        let executable = test_build::mac_app().join("Contents/MacOS/agent");
        let process = Command::new("/usr/bin/sandbox-exec")
            .args(["-f", "tests/apple/mac/loopback.sb"])
            .arg(executable)
            .env("HOME", &home.0)
            .env("CFFIXED_USER_HOME", &home.0)
            .env("AGENT_LOCAL_WORKSPACE_SERVICE", home.0.join("service.json"))
            .spawn()?;
        Ok(Self {
            process,
            workspaces: Default::default(),
            _home: home,
            started: std::time::Instant::now(),
        })
    }

    pub(super) fn check(&self, args: &[&str]) -> io::Result<()> {
        static DRIVER: OnceLock<PathBuf> = OnceLock::new();
        let driver = DRIVER.get_or_init(|| {
            let directory = std::env::var_os("AGENT_GALLERY_DIR")
                .map(PathBuf::from)
                .unwrap_or_else(|| test_build::mac_app().parent().unwrap().to_owned());
            let output = directory.join("ui_driver");
            let status = Command::new("swiftc")
                .args([
                    "tests/ui/startup/startup.swift",
                    "tests/ui/conversations/conversations.swift",
                    "tests/ui/devices/devices.swift",
                    "tests/ui/switch_workspace/switch_workspace.swift",
                    "tests/ui/conversation_errors/conversation_errors.swift",
                    "tests/apple/mac/ui_driver.swift",
                    "tests/ui/screen_gallery/core/capture/capture_screen.swift",
                ])
                .arg("-o")
                .arg(&output)
                .status()
                .unwrap();
            assert!(
                status.success(),
                "Could not compile the accessibility driver"
            );
            output
        });
        let status = Command::new(driver)
            .arg(self.process.id().to_string())
            .args(args)
            .status()?;
        if !status.success() {
            return Err(io::Error::other(format!(
                "UI check exited {status}: {args:?}"
            )));
        }
        Ok(())
    }
}

impl Drop for Mac {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
        eprintln!(
            "{} app runtime {:.2?}",
            std::thread::current().name().unwrap_or("Mac"),
            self.started.elapsed()
        );
    }
}
