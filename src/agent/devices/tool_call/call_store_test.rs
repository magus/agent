use super::{CallStore, ToolReply, ToolStatus, call_id};
use crate::core::temp_dir::TempDir;
use serde_json::json;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

const LONG: Duration = Duration::from_secs(10);

#[test]
fn a_call_runs_once_and_keeps_its_result_after_a_restart() {
    let directory = TempDir::new().unwrap();
    let id = call_id(&["workspace", "chat"], "handle");
    let runs = Arc::new(AtomicUsize::new(0));
    let request = json!({"command": "first"});
    let start = |store: &Arc<CallStore>, request| {
        let runs = runs.clone();
        store.start(&id, request, move |_| {
            runs.fetch_add(1, Ordering::SeqCst);
            ToolReply::completed(json!("done"))
        })
    };

    let store = CallStore::new(directory.0.join("tool_calls"));
    start(&store, request.clone()).unwrap();
    start(&store, request.clone()).unwrap();
    let reply = store.wait(&id, LONG).unwrap().unwrap();
    assert_eq!(reply, ToolReply::completed(json!("done")));

    let restarted = CallStore::new(directory.0.join("tool_calls"));
    start(&restarted, request).unwrap();
    assert_eq!(restarted.wait(&id, LONG).unwrap(), Some(reply));
    let changed = start(&restarted, json!({"command": "second"}));
    assert!(changed.unwrap_err().to_string().contains("different call"));
    assert_eq!(runs.load(Ordering::SeqCst), 1);
}

#[test]
fn a_call_cut_off_by_a_restart_is_interrupted_and_never_repeated() {
    let directory = TempDir::new().unwrap();
    let id = call_id(&["workspace"], "handle");
    let request = json!({"command": "first"});
    let store = CallStore::new(directory.0.join("tool_calls"));
    store.record(&id, &request).unwrap();

    let restarted = CallStore::new(directory.0.join("tool_calls"));
    restarted
        .start(&id, request, |_| panic!("the call ran again"))
        .unwrap();
    let reply = restarted.wait(&id, Duration::ZERO).unwrap().unwrap();
    assert_eq!(reply.status, ToolStatus::Interrupted);
    assert!(restarted.wait(&"0".repeat(64), LONG).unwrap().is_none());
}

#[test]
fn a_late_result_does_not_bring_back_a_deleted_workspace() {
    let directory = TempDir::new().unwrap();
    let workspace = directory.0.join("workspace");
    std::fs::create_dir(&workspace).unwrap();
    let store = CallStore::new(workspace.join("tool_calls"));
    let id = call_id(&["workspace"], "handle");
    store.record(&id, &json!({})).unwrap();

    std::fs::remove_dir_all(&workspace).unwrap();
    store.finish(&id, &json!({}), &ToolReply::completed(json!("late")));
    assert!(!workspace.exists());
}
