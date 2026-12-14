use super::{clean, matches_device};
use serde_json::json;

#[test]
fn a_missing_inventory_or_an_installed_app_blocks_reuse() {
    let mut apps = json!({});
    assert!(!clean(&apps));

    apps["com.apple.Preferences"] = json!({});
    assert!(clean(&apps));

    for bundle in [
        "com.iamnoah.agent",
        "com.iamnoah.agent.layout-tests.xctrunner",
    ] {
        let mut dirty = apps.clone();
        dirty[bundle] = json!({});
        assert!(!clean(&dirty));
    }
}

#[test]
fn only_the_recorded_booted_test_phone_can_run() {
    let device_list = json!([{
        "udid": "guest-id",
        "name": "test phone",
        "deviceTypeIdentifier": "iPhone",
        "state": "Booted"
    }]);
    let matches =
        |list: &serde_json::Value| matches_device(list, "guest-id", "test phone", "iPhone");
    assert!(matches(&device_list));

    for (field, value) in [
        ("udid", "other-id"),
        ("name", "Agent Manual"),
        ("deviceTypeIdentifier", "iPad"),
        ("state", "Shutdown"),
    ] {
        let mut other = device_list.clone();
        other[0][field] = json!(value);
        assert!(!matches(&other));
    }

    assert!(!matches(&json!(null)));
}
