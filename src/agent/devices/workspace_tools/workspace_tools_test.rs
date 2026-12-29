use super::{TestWorkspace, ToolCaller, ToolOutcome};
use crate::devices::tool_call::{ToolStatus, call_id, delete_old_results};
use crate::protocol::ToolName;
use serde_json::{Value, json};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::channel;
use std::thread;
use std::time::{Duration, Instant, SystemTime};
use uuid::Uuid;

struct Shell<'a> {
    workspace: &'a TestWorkspace,
    handle: String,
    command: String,
}

impl<'a> Shell<'a> {
    fn new(workspace: &'a TestWorkspace, command: impl Into<String>) -> Self {
        Self {
            workspace,
            handle: Uuid::new_v4().to_string(),
            command: command.into(),
        }
    }

    fn run(&self, wait_ms: u64) -> ToolOutcome {
        let arguments = json!({
            "handle": self.handle, "device": "Studio Mac", "command": self.command,
            "cwd": self.workspace.directory.0, "wait_ms": wait_ms
        });
        self.workspace.call(ToolName::Shell, arguments)
    }

    fn check(&self, wait_ms: u64) -> ToolOutcome {
        let arguments = json!({"handle": self.handle, "wait_ms": wait_ms});
        self.workspace.call(ToolName::Check, arguments)
    }

    fn cancel(&self) -> ToolOutcome {
        self.workspace
            .call(ToolName::Cancel, json!({"handle": self.handle}))
    }
}

impl TestWorkspace {
    fn call(&self, tool: ToolName, arguments: Value) -> ToolOutcome {
        self.tools.call(&self.caller("chat"), tool, arguments)
    }

    fn runs(&self) -> String {
        fs::read_to_string(self.directory.0.join("runs")).unwrap_or_default()
    }
}

fn error(outcome: &ToolOutcome) -> &str {
    outcome.reply.error.as_deref().unwrap_or_default()
}

#[test]
fn a_dropped_connection_never_runs_a_command_twice() {
    let workspace = TestWorkspace::new();
    let shell = Shell::new(&workspace, "printf x >> runs; sleep 1; printf done; exit 3");
    let outcome = thread::scope(|scope| {
        let call = scope.spawn(|| shell.run(20_000));
        while workspace.runs().is_empty() {
            thread::sleep(Duration::from_millis(5));
        }
        workspace.mac.drop_connection();
        call.join().unwrap()
    });
    assert_eq!(
        outcome.json(),
        json!({
            "handle": shell.handle, "status": "completed", "error": null,
            "output": {"exit_code": 3, "stdout": "done", "stderr": "", "truncated": false}
        })
    );

    // The same call returns the same result, even while the Mac is away.
    workspace.mac.go_offline();
    assert_eq!(shell.run(0).json(), outcome.json());
    assert_eq!(shell.check(0).json(), outcome.json());
    assert_eq!(workspace.runs(), "x");

    let changed = Shell {
        handle: shell.handle.clone(),
        ..Shell::new(&workspace, "printf y >> runs")
    };
    workspace.mac.come_back();
    assert!(error(&changed.run(0)).contains("different call"));
    assert_eq!(workspace.runs(), "x");
}

#[test]
fn a_call_that_never_reached_its_mac_does_not_run_later() {
    let workspace = TestWorkspace::new();
    let shell = Shell::new(&workspace, "printf x >> runs");
    let arguments = json!({
        "handle": shell.handle, "device": workspace.mac.id(), "command": shell.command,
        "cwd": workspace.directory.0, "wait_ms": 20_000
    });
    thread::scope(|scope| {
        // The connection drops after the call is saved and before it is sent.
        let (dropped, wait_for_drop) = channel();
        let checks = AtomicUsize::new(0);
        let service = workspace.tools.service.clone();
        let mac = workspace.mac.id();
        let online = workspace.mac.online.clone();
        let caller = ToolCaller {
            send_with_access: Arc::new(move |_, send| {
                if checks.fetch_add(1, Ordering::SeqCst) == 1 {
                    online.store(false, Ordering::SeqCst);
                    let link = service.links.wait_for(&mac, Duration::ZERO);
                    link.unwrap().close();
                    dropped.send(()).unwrap();
                }
                send()
            }),
            ..workspace.caller("chat")
        };
        let tools = &workspace.tools;
        let started = scope.spawn(move || tools.call(&caller, ToolName::Shell, arguments));
        wait_for_drop.recv().unwrap();
        let cancelled = scope.spawn(|| shell.cancel());
        thread::sleep(Duration::from_millis(100));
        workspace.mac.come_back();

        for outcome in [started.join().unwrap(), cancelled.join().unwrap()] {
            assert_eq!(outcome.reply.status, ToolStatus::Failed);
            assert!(error(&outcome).starts_with("Nothing ran."));
        }
    });
    assert_eq!(shell.check(0).reply.status, ToolStatus::Failed);
    assert_eq!(workspace.runs(), "");

    assert_eq!(shell.run(20_000).reply.status, ToolStatus::Completed);
    assert_eq!(workspace.runs(), "x");
}

#[test]
fn a_command_keeps_running_while_its_mac_is_disconnected() {
    let workspace = TestWorkspace::new();
    let shell = Shell::new(&workspace, "printf x >> runs; sleep 1; printf done");
    assert_eq!(shell.run(0).reply.status, ToolStatus::Running);
    while workspace.runs().is_empty() {
        thread::sleep(Duration::from_millis(5));
    }
    workspace.mac.go_offline();

    let lost = shell.check(100);
    assert_eq!(lost.reply.status, ToolStatus::Running);
    assert!(error(&lost).contains("Call check with this handle"));

    workspace.mac.come_back();
    let finished = shell.check(20_000);
    assert_eq!(finished.reply.status, ToolStatus::Completed);
    assert_eq!(finished.reply.output["stdout"], "done");
    assert_eq!(workspace.runs(), "x");
}

#[test]
fn an_offline_mac_runs_nothing_and_accepts_the_same_handle_later() {
    let workspace = TestWorkspace::new();
    workspace.mac.go_offline();
    let shell = Shell::new(&workspace, "printf x >> runs");
    let started = Instant::now();
    let offline = shell.run(20_000);
    assert_eq!(offline.reply.status, ToolStatus::Failed);
    assert!(error(&offline).contains("offline, so nothing ran"));
    assert!(started.elapsed() < Duration::from_secs(5));
    let state = workspace.tools.state(&workspace.caller("chat"), "Studio");
    assert_eq!(
        state["device_list"],
        json!([{
            "id": workspace.mac.id(), "name": "Studio Mac", "online": false, "tool_list": []
        }])
    );

    workspace.mac.come_back();
    assert_eq!(workspace.runs(), "");
    assert_eq!(shell.run(20_000).reply.status, ToolStatus::Completed);
    assert_eq!(workspace.runs(), "x");
    let state = workspace.tools.state(&workspace.caller("chat"), "Studio");
    assert_eq!(state["device_list"][0]["online"], true);
    assert_eq!(state["device_list"][0]["tool_list"][0], "shell");
}

#[test]
fn revoked_access_blocks_new_calls_and_results() {
    let workspace = TestWorkspace::new();
    let running = Shell::new(&workspace, "sleep 30");
    assert_eq!(running.run(0).reply.status, ToolStatus::Running);
    let finished = Shell::new(&workspace, "printf secret");
    assert_eq!(finished.run(20_000).reply.output["stdout"], "secret");

    workspace.allowed.store(false, Ordering::SeqCst);
    let blocked = Shell::new(&workspace, "printf x >> runs");
    for outcome in [
        blocked.run(20_000),
        running.check(0),
        finished.check(0),
        finished.run(0),
    ] {
        assert_eq!(outcome.reply.status, ToolStatus::Failed);
        assert_eq!(outcome.reply.output, Value::Null);
    }
    let state = workspace.tools.state(&workspace.caller("chat"), "Studio");
    assert_eq!(state["device_list"], json!([]));
    assert_eq!(workspace.runs(), "");

    workspace.allowed.store(true, Ordering::SeqCst);
    assert_eq!(running.cancel().reply.status, ToolStatus::Cancelled);
}

#[test]
fn a_running_command_shows_its_output_and_can_be_cancelled() {
    let workspace = TestWorkspace::new();
    let shell = Shell::new(&workspace, "printf started; sleep 30");
    let progress = shell.run(1000);
    assert_eq!(progress.reply.status, ToolStatus::Running);
    assert_eq!(progress.reply.output["stdout"], "started");
    assert_eq!(progress.reply.output["exit_code"], Value::Null);

    // Handles belong to the caller that made them.
    let other = workspace.caller("another-chat");
    let arguments = json!({"handle": shell.handle});
    let outcome = workspace.tools.call(&other, ToolName::Cancel, arguments);
    assert!(error(&outcome).contains("You have no call with this handle"));
    assert_eq!(shell.check(0).reply.status, ToolStatus::Running);

    let cancelled = shell.cancel();
    assert_eq!(cancelled.reply.status, ToolStatus::Cancelled);
    assert_eq!(cancelled.reply.output["stdout"], "started");
}

#[test]
fn calls_with_missing_or_extra_fields_run_nothing() {
    let workspace = TestWorkspace::new();
    let handle = Uuid::new_v4().to_string();
    let valid = json!({
        "handle": handle, "device": "Studio Mac", "command": "printf x >> runs",
        "cwd": workspace.directory.0, "wait_ms": 0
    });
    for (field, value) in [
        ("handle", json!("first")),
        ("device", json!("Another Mac")),
        ("cwd", json!("relative")),
        ("wait_ms", json!(50_001)),
        ("wait_ms", Value::Null),
        ("timeout_ms", json!(0)),
        ("timeout_seconds", json!(5)),
    ] {
        let mut arguments = valid.clone();
        arguments[field] = value;
        let outcome = workspace.call(ToolName::Shell, arguments);
        assert_eq!(outcome.reply.status, ToolStatus::Failed, "{field}");
    }
    let action = json!({"handle": handle, "device": "Studio Mac", "action": {"operation": "quit"}});
    let outcome = workspace.call(ToolName::Computer, action);
    assert_eq!(error(&outcome), "Unsupported computer action");
    thread::sleep(Duration::from_millis(200));
    assert_eq!(workspace.runs(), "");
}

#[test]
fn a_screenshot_arrives_as_bytes_and_is_kept_with_its_call() {
    let workspace = TestWorkspace::new();
    let handle = Uuid::new_v4().to_string();
    let image = vec![0xa5; 540_000];
    let action = json!({"operation": "capture"});

    // Stand in for the desktop service, which cannot run inside a test.
    let mac = workspace.mac.mac.directory();
    let picture = mac.join("capture.jpg");
    fs::write(&picture, &image).unwrap();
    let id = call_id(&["test-workspace", "chat"], &handle);
    let capture = json!({"width": 100, "file": {"device": workspace.mac.id(), "path": picture}});
    let saved = json!({
        "request": {"tool": "computer", "action": action},
        "reply": {"status": "completed", "error": null,
            "output": {"capture": capture, "locked": false}}
    });
    fs::create_dir_all(mac.join("tool_calls")).unwrap();
    let file = mac.join(format!("tool_calls/{id}.json"));
    fs::write(file, saved.to_string()).unwrap();

    let arguments = json!({"handle": handle, "device": workspace.mac.id(), "action": action});
    let outcome = workspace.call(ToolName::Computer, arguments);
    assert_eq!(outcome.reply.output["capture"]["width"], 100);
    assert!(outcome.screenshot.as_ref() == Some(&image));

    workspace.mac.go_offline();
    let check = json!({"handle": handle, "wait_ms": 0});
    let checked = workspace.call(ToolName::Check, check);
    assert!(checked.screenshot == Some(image));
}

#[test]
fn copies_keep_folders_intact_between_a_mac_and_the_workspace() {
    let workspace = TestWorkspace::new();
    let source = workspace.mac.mac.directory().join("original");
    fs::create_dir(&source).unwrap();
    let large: Vec<u8> = (0..5_000_001u32).map(|index| index as u8).collect();
    fs::write(source.join("run"), &large).unwrap();
    fs::set_permissions(source.join("run"), fs::Permissions::from_mode(0o751)).unwrap();
    fs::write(source.join("empty"), b"").unwrap();

    let mac = |path: &std::path::Path| json!({"device": "Studio Mac", "path": path});
    let saved = json!({"device": "local", "path": "saved"});
    let returned = workspace.mac.mac.directory().join("returned");
    let copy = |source: Value, destination: Value| {
        let arguments = json!({
            "handle": Uuid::new_v4().to_string(), "source": source, "destination": destination,
            "overwrite": false, "wait_ms": 20_000
        });
        workspace.call(ToolName::Copy, arguments)
    };
    let upload = copy(mac(&source), saved.clone());
    assert_eq!(
        upload.reply.status,
        ToolStatus::Completed,
        "{}",
        error(&upload)
    );
    let download = copy(saved.clone(), mac(&returned));
    let receipt = &download.reply.output;
    assert_eq!(receipt["size"], large.len());
    assert_eq!(receipt["file_count"], 2);
    assert_eq!(receipt["sha256"], upload.reply.output["sha256"]);
    assert!(fs::read(returned.join("run")).unwrap() == large);
    let mode = fs::metadata(returned.join("run")).unwrap().permissions();
    assert_eq!(mode.mode() & 0o777, 0o751);

    let again = copy(saved, mac(&returned));
    assert_eq!(again.reply.status, ToolStatus::Failed);
    assert!(error(&again).contains("already exists"));
    let escape = copy(
        mac(&source),
        json!({"device": "local", "path": "../outside"}),
    );
    assert!(error(&escape).contains("transfers folder"));
}

#[test]
fn a_copy_works_once_its_mac_is_back_and_its_result_needs_access() {
    let workspace = TestWorkspace::new();
    let source = workspace.directory.0.join("source");
    let destination = workspace.directory.0.join("destination");
    fs::write(&source, "abc").unwrap();
    let handle = Uuid::new_v4().to_string();
    let copy = || {
        let arguments = json!({
            "handle": handle, "source": {"device": "Studio Mac", "path": source},
            "destination": {"device": "Studio Mac", "path": destination},
            "overwrite": false, "wait_ms": 20_000
        });
        workspace.call(ToolName::Copy, arguments)
    };
    workspace.mac.go_offline();
    assert!(error(&copy()).contains("offline, so nothing was copied"));
    workspace.mac.come_back();
    assert_eq!(copy().reply.status, ToolStatus::Completed);
    assert_eq!(fs::read_to_string(&destination).unwrap(), "abc");

    let check = || {
        let arguments = json!({"handle": handle, "wait_ms": 0});
        workspace.call(ToolName::Check, arguments)
    };
    assert_eq!(check().reply.output["size"], 3);
    workspace.allowed.store(false, Ordering::SeqCst);
    assert_eq!(check().reply.output, Value::Null);
}

#[test]
fn a_call_with_a_deleted_result_says_so_and_runs_nothing() {
    let workspace = TestWorkspace::new();
    let shell = Shell::new(&workspace, "printf x >> runs; printf private");
    assert_eq!(shell.run(20_000).reply.output["stdout"], "private");

    // Nobody asked for this result, so only the Mac knows the command ended.
    let unread = Shell::new(&workspace, "printf y >> runs; printf private");
    assert_eq!(unread.run(0).reply.status, ToolStatus::Running);
    let mac_calls = workspace.mac.mac.directory().join("tool_calls");
    let finished_on_mac = || {
        let files = fs::read_dir(&mac_calls).unwrap();
        let texts = files.map(|file| fs::read_to_string(file.unwrap().path()).unwrap_or_default());
        texts.filter(|text| text.contains("\"completed\"")).count()
    };
    while finished_on_mac() < 2 {
        thread::sleep(Duration::from_millis(20));
    }

    let source = workspace.directory.0.join("source");
    let destination = workspace.directory.0.join("destination");
    fs::write(&source, "abc").unwrap();
    let handle = Uuid::new_v4().to_string();
    let copy = || {
        let arguments = json!({
            "handle": handle, "source": {"device": "Studio Mac", "path": source},
            "destination": {"device": "Studio Mac", "path": destination},
            "overwrite": false, "wait_ms": 20_000
        });
        workspace.call(ToolName::Copy, arguments)
    };
    assert_eq!(copy().reply.status, ToolStatus::Completed);
    fs::remove_file(&destination).unwrap();

    for folder in [mac_calls.clone(), workspace.directory.0.join("tool_calls")] {
        for file in fs::read_dir(&folder).unwrap() {
            let path = file.unwrap().path();
            let file = fs::File::options().append(true).open(path).unwrap();
            let day_ago = SystemTime::now() - Duration::from_secs(25 * 60 * 60);
            file.set_modified(day_ago).unwrap();
        }
        delete_old_results(&folder).unwrap();
    }

    for outcome in [
        shell.run(20_000),
        shell.check(0),
        shell.cancel(),
        unread.check(20_000),
        copy(),
    ] {
        assert_eq!(outcome.reply.status, ToolStatus::Completed);
        assert_eq!(outcome.reply.output, Value::Null);
        assert!(error(&outcome).contains("result was deleted"));
    }
    assert_eq!(workspace.runs(), "xy");
    assert!(!destination.exists());
}
