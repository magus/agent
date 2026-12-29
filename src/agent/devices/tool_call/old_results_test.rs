use super::{CallStore, ToolReply, ToolStatus, call_id, delete_old_results};
use crate::core::temp_dir::TempDir;
use serde_json::json;
use std::fs::{self, File};
use std::path::Path;
use std::time::{Duration, SystemTime};

const HOUR: Duration = Duration::from_secs(60 * 60);

fn end_earlier(folder: &Path, id: &str, age: Duration) {
    for extension in ["json", "jpg"] {
        if let Ok(file) = File::options()
            .append(true)
            .open(folder.join(id).with_extension(extension))
        {
            file.set_modified(SystemTime::now() - age).unwrap();
        }
    }
}

#[test]
fn a_result_is_deleted_a_day_after_its_call_ends() {
    let directory = TempDir::new().unwrap();
    let store = CallStore::new(directory.0.clone());
    let save = |name: &str, reply: Option<ToolReply>, age: Duration| {
        let id = call_id(&["workspace"], name);
        let request = json!({"command": "private command"});
        store.record(&id, &request).unwrap();
        if let Some(reply) = reply {
            store.finish(&id, &request, &reply);
            store.save_screenshot(&id, b"private image").unwrap();
        }
        end_earlier(&directory.0, &id, age);
        id
    };
    let done = ToolReply::completed(json!("private output"));
    let failed = ToolReply::failed("private error");
    let old = save("old", Some(done.clone()), 25 * HOUR);
    let old_failure = save("old failure", Some(failed), 25 * HOUR);
    let recent = save("recent", Some(done.clone()), 23 * HOUR);
    let unfinished = save("unfinished", None, 25 * HOUR);
    let partial = directory.0.join("partial.tmp");
    fs::write(&partial, "private output").unwrap();
    let day_ago = SystemTime::now() - 25 * HOUR;
    let file = File::options().append(true).open(&partial).unwrap();
    file.set_modified(day_ago).unwrap();

    delete_old_results(&directory.0).unwrap();

    for (id, status) in [
        (&old, ToolStatus::Completed),
        (&old_failure, ToolStatus::Failed),
    ] {
        let record = fs::read_to_string(directory.0.join(format!("{id}.json"))).unwrap();
        assert!(!record.contains("private"), "{record}");
        assert!(store.saved_screenshot(id).unwrap().is_none());

        // Repeating the call runs nothing, even after a restart.
        let restarted = CallStore::new(directory.0.clone());
        let request = json!({"command": "private command"});
        restarted
            .start(id, request, |_| panic!("the call ran again"))
            .unwrap();
        let reply = restarted.wait(id, Duration::ZERO).unwrap().unwrap();
        assert_eq!(reply.status, status);
        assert!(reply.error.unwrap().contains("result was deleted"));
    }
    assert!(!partial.exists());

    let kept = store.saved(&recent).unwrap().unwrap();
    assert_eq!(kept.reply, done);
    assert!(store.saved_screenshot(&recent).unwrap().is_some());
    let running = store.saved(&unfinished).unwrap().unwrap();
    assert_eq!(running.request["command"], "private command");

    // A later check leaves the small record as it is.
    end_earlier(&directory.0, &old, 25 * HOUR);
    let record = || fs::metadata(directory.0.join(format!("{old}.json"))).unwrap();
    let modified = record().modified().unwrap();
    delete_old_results(&directory.0).unwrap();
    assert_eq!(record().modified().unwrap(), modified);
}

#[test]
fn one_unreadable_file_does_not_keep_the_others() {
    let directory = TempDir::new().unwrap();
    for name in ["broken.json", "image.jpg"] {
        let path = directory.0.join(name);
        fs::write(&path, "not json").unwrap();
        let file = File::options().append(true).open(&path).unwrap();
        file.set_modified(SystemTime::now() - 25 * HOUR).unwrap();
    }
    delete_old_results(&directory.0).unwrap();
    assert!(!directory.0.join("image.jpg").exists());
    delete_old_results(&directory.0.join("missing")).unwrap();
}
