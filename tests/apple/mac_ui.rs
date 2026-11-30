use super::desktop::{exclusive_desktop, shared_desktop};
use super::{mock_service::Request, test_build};
use crate::protocol::{ConversationView, Entry, ServiceRequest, Target, ToolRequest};
use serde_json::{Value, json};
use std::fs;
use std::io;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::OnceLock;
use uuid::Uuid;

#[test]
fn simultaneous_conversations() -> io::Result<()> {
    let _desktop = shared_desktop();
    let first = Mac::with_reply("First Mac reply")?;
    let second = Mac::with_reply("Second Mac reply")?;
    first.check(&["isolated", "First Mac reply", "Second Mac reply"])?;
    second.check(&["isolated", "Second Mac reply", "First Mac reply"])?;
    first.check(&["isolated", "First Mac reply", "Second Mac reply"])?;
    Ok(())
}

#[test]
fn startup_error() -> io::Result<()> {
    let _desktop = shared_desktop();
    let home = Home::new()?;
    fs::write(
        home.0.join("Library"),
        "Prevent creation of Application Support",
    )?;
    let mac = Mac::launch(home)?;
    mac.check(&["startup_error"])
}

#[test]
fn copy_receipt() -> io::Result<()> {
    let _desktop = shared_desktop();
    let mac = Mac::scenario(
        |_| {
            vec![tool_entry(
                "SHA-256 verified",
                "phone",
                json!({
                    "tool":"copy","source":{"device":"Mac","path":"/example.txt"},
                    "destination":{"device":"phone","path":"/copied.txt"}
                }),
                true,
            )]
        },
        |_| Ok(None),
    )?;
    mac.check(&[
        "press_read",
        "Copy example.txt, phone, completed",
        "SHA-256 verified",
    ])
}

#[test]
fn answer_buttons() -> io::Result<()> {
    let _desktop = shared_desktop();
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    };
    let answered = Arc::new(AtomicBool::new(false));
    let state = answered.clone();
    let mac = Mac::scenario(
        move |_| {
            let finished = state.load(Ordering::SeqCst);
            let mut entries = vec![tool_entry(
                "",
                "",
                json!({
                    "tool":"show_buttons","question":"When should we meet?","buttons":["Morning","Afternoon"]
                }),
                finished,
            )];
            if finished {
                entries.push(Entry::text("You", "Selection received"));
            }
            entries
        },
        move |request| {
            if let ServiceRequest::Answer {
                id,
                request_id,
                label,
            } = request.operation
            {
                assert_eq!(id, request.chat_id);
                assert_eq!(request_id, "q1");
                assert_eq!(label, "Afternoon");
                answered.store(true, Ordering::SeqCst);
                return Ok(Some(json!({"accepted":true})));
            }
            Ok(None)
        },
    )?;
    mac.check(&["press_read", "Afternoon", "Selection received"])
}

#[test]
fn permission_button() -> io::Result<()> {
    let _desktop = shared_desktop();
    let mac = Mac::scenario(
        |sender| vec![Entry::text("Desktop permissions", &sender.id)],
        |_| Ok(None),
    )?;
    mac.check(&[
        "press_read",
        "Open Desktop Permissions",
        "Desktop Permissions",
    ])
}

#[test]
fn long_history() -> io::Result<()> {
    let _desktop = shared_desktop();
    let mac = Mac::scenario(
        |_| {
            let mut entries = Vec::new();
            for index in 0..32 {
                entries.push(Entry::text("You", format!("Question {index}")));
                entries.push(Entry::text("Agent", "Example paragraph.\n\n".repeat(8)));
            }
            entries.push(Entry::text("Agent", "Latest fixture reply"));
            entries
        },
        |_| Ok(None),
    )?;
    mac.check(&["long_history"])
}

fn tool_entry(text: &str, host: &str, tool: Value, finished: bool) -> Entry {
    let mut entry = Entry::text("Tool", text);
    entry.request = Some(ToolRequest {
        owner: String::new(),
        id: "q1".into(),
        call_id: "call".into(),
        host: host.into(),
        tool,
        status: if finished { "completed" } else { "waiting" }.into(),
        finished,
    });
    entry
}

#[test]
fn layout() -> io::Result<()> {
    let _desktop = exclusive_desktop();
    let mac = Mac::with_reply("Layout example")?;
    let page = test_build::mac_app().join("Contents/Resources/markdown/index.html");
    mac.check(&["layout", page.to_str().unwrap()])
}

#[test]
fn rename_peer() -> io::Result<()> {
    let _desktop = exclusive_desktop();
    let mac = Mac::with_reply("Rename example")?;
    mac.check(&["rename_peer"])
}

#[test]
fn find() -> io::Result<()> {
    let _desktop = exclusive_desktop();
    let mac = Mac::with_reply("Find example")?;
    mac.check(&["find"])
}

#[test]
fn switch_service() -> io::Result<()> {
    let _desktop = exclusive_desktop();
    let mac = Mac::with_reply("First chat reply")?;
    mac.check(&["switch_service", &mac.workspaces.other])
}

#[test]
fn connection_error() -> io::Result<()> {
    let _desktop = exclusive_desktop();
    let mac = Mac::scenario(
        |_| vec![Entry::text("Agent", "Ready")],
        |request| {
            if request.other_workspace && matches!(request.operation, ServiceRequest::List) {
                return Err(io::Error::other("Service fixture is offline"));
            }
            Ok(None)
        },
    )?;
    mac.check(&["connection_error", &mac.workspaces.other])
}

#[test]
fn chat_error() -> io::Result<()> {
    let _desktop = exclusive_desktop();
    let message = "Couldn’t load conversations.\nThe connection closed before the service finished sending the conversation list. Try connecting again.";
    let mac = Mac::scenario(
        |_| vec![Entry::text("Agent", "Ready")],
        move |request| {
            if matches!(request.operation, ServiceRequest::Create { .. }) {
                return Err(io::Error::other(message));
            }
            Ok(None)
        },
    )?;
    mac.check(&["chat_error", message])
}

#[test]
fn conversation_error() -> io::Result<()> {
    use std::sync::{Mutex, mpsc};
    use std::time::Duration;
    let _desktop = exclusive_desktop();
    let (started, pending) = mpsc::channel();
    let (release, waiting) = mpsc::channel();
    let waiting = Mutex::new(waiting);
    let mac = Mac::with_conversation(
        |_| ConversationView {
            entry_list: vec![Entry::text("Agent", "First reply")],
            status: "Running".into(),
            ..Default::default()
        },
        move |request| {
            if let ServiceRequest::Stop { id } = request.operation {
                assert_eq!(id, request.chat_id);
                started.send(()).unwrap();
                waiting
                    .lock()
                    .unwrap()
                    .recv_timeout(Duration::from_secs(15))
                    .map_err(io::Error::other)?;
                return Err(io::Error::other("Couldn’t stop the response."));
            }
            Ok(None)
        },
    )?;
    mac.check(&["stop"])?;
    pending
        .recv_timeout(Duration::from_secs(10))
        .map_err(io::Error::other)?;
    mac.check(&["select", "Second chat"])?;
    release.send(()).unwrap();
    mac.check(&["read_without_error", "Second chat reply"])?;
    mac.check(&["select", "Example chat"])?;
    mac.check(&["read", "Couldn’t stop the response."])?;
    // Once the error is visible in its own chat, check the other chat again.
    mac.check(&["select", "Second chat"])?;
    mac.check(&["read_without_error", "Second chat reply"])?;
    mac.check(&["select", "Example chat"])?;
    mac.check(&["stop"])?;
    pending
        .recv_timeout(Duration::from_secs(10))
        .map_err(io::Error::other)?;
    mac.check(&["switch_workspace", &mac.workspaces.other])?;
    release.send(()).unwrap();
    mac.check(&["workspace_closed", "Second chat reply"])?;
    mac.check(&["read_without_error", "Second chat reply"])?;
    mac.check(&["switch_workspace", &mac.workspaces.first])?;
    mac.check(&["read_without_error", "First reply"])?;
    Ok(())
}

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
    workspaces: super::mock_service::Workspaces,
    _home: Home,
    started: std::time::Instant,
}

impl Mac {
    fn with_reply(reply: &str) -> io::Result<Self> {
        let reply = reply.to_owned();
        Self::scenario(move |_| vec![Entry::text("Agent", &reply)], |_| Ok(None))
    }

    fn scenario(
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

    fn with_conversation(
        view: impl Fn(&Target) -> ConversationView + Send + Sync + 'static,
        respond: impl Fn(Request<'_>) -> io::Result<Option<Value>> + Send + Sync + 'static,
    ) -> io::Result<Self> {
        let home = Home::new()?;
        let workspaces = super::mock_service::start(&home.0, view, respond)?;
        let mut mac = Self::launch(home)?;
        mac.workspaces = workspaces;
        Ok(mac)
    }

    pub(super) fn launch(home: Home) -> io::Result<Self> {
        let executable = test_build::mac_app().join("Contents/MacOS/agent");
        let process = Command::new("/usr/bin/sandbox-exec")
            .args(["-f", "tests/saved_conversation/loopback.sb"])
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
            let output = test_build::mac_app().parent().unwrap().join("ui-driver");
            let status = Command::new("swiftc")
                .args([
                    "tests/apple/mac/main.swift",
                    "tests/screen_gallery/captureScreen.swift",
                    "tests/layout/RendererLayout.swift",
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
        assert!(status.success(), "UI check failed: {args:?}");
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
