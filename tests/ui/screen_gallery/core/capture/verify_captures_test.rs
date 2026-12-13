use super::super::temp_dir::TempDir;
use super::*;

#[test]
fn stale_images_cannot_satisfy_a_focused_run() -> io::Result<()> {
    let directory = TempDir::new()?;
    let state = directory.0.join("agent/secret_key/initial");
    fs::create_dir_all(&state)?;
    for file in [
        "iphone.png",
        "iphone.key.json",
        "macos.png",
        "iphone.reference.png",
    ] {
        fs::write(state.join(file), [])?;
    }

    clear_previous_captures(&directory.0, "iphone")?;
    assert!(!state.join("iphone.png").exists());
    assert!(!state.join("iphone.key.json").exists());
    assert!(state.join("macos.png").exists());
    assert!(state.join("iphone.reference.png").exists());

    let error = compare_captures(&directory.0, "iphone", true).unwrap_err();
    assert_eq!(error.to_string(), "No gallery images captured");
    Ok(())
}

#[test]
fn only_full_runs_require_every_capture() {
    let captured = ["agent/workspace/workspace_role_admin"];
    let missing = ["agent/welcome/initial"];
    check_coverage(&captured, &missing, "macos", true).unwrap();

    let error = check_coverage(&captured, &missing, "macos", false).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("agent/welcome/initial/macos.png")
    );
    check_coverage(&captured, &[], "macos", false).unwrap();
}
