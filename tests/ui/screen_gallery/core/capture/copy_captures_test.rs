use super::super::temp_dir::TempDir;
use super::*;

#[test]
fn unregistered_capture_names_the_file_and_registry() -> io::Result<()> {
    let container = TempDir::new()?;
    let output = TempDir::new()?;
    let gallery = container.0.join("Documents/gallery");
    let state = gallery.join("agent/welcome/typo");
    fs::create_dir_all(&state)?;
    fs::write(state.join("iphone.png"), [])?;

    let error = copy_captures("iphone", &container.0, &output.0)
        .unwrap_err()
        .to_string();
    assert!(error.contains("agent/welcome/typo/iphone.png"));
    assert!(error.contains("sections.rs"));
    assert!(output.0.join("agent/welcome/typo/iphone.png").exists());
    Ok(())
}

#[test]
fn registered_state_rejects_extra_images() -> io::Result<()> {
    let root = TempDir::new()?;
    let state = root.0.join("agent/secret_key/initial");
    fs::create_dir_all(&state)?;
    fs::write(state.join("macos.png"), [])?;
    fs::write(state.join("macos.key.json"), [])?;
    check_registration(&root.0, &root.0, "macos")?;

    fs::write(state.join("extra.png"), [])?;
    let error = check_registration(&root.0, &root.0, "macos").unwrap_err();
    assert!(
        error
            .to_string()
            .contains("agent/secret_key/initial/extra.png")
    );
    Ok(())
}

#[test]
fn valid_capture_does_not_hide_wrong_platform() -> io::Result<()> {
    let container = TempDir::new()?;
    let output = TempDir::new()?;
    let state = container.0.join("Documents/gallery/agent/welcome/initial");
    fs::create_dir_all(&state)?;
    fs::write(state.join("iphone.png"), [])?;
    fs::write(state.join("macos.png"), [])?;

    for (platform, unexpected) in [("iphone", "macos"), ("macos", "iphone")] {
        let error = copy_captures(platform, &container.0, &output.0)
            .unwrap_err()
            .to_string();
        assert!(error.contains(&format!("agent/welcome/initial/{unexpected}.png")));
        assert!(error.contains(&format!("Expected {platform}.png")));
    }
    Ok(())
}

#[test]
fn settings_requires_only_a_mac_capture() {
    let settings = "agent/settings/initial";
    assert!(capture_paths("macos").any(|path| path == settings));
    assert!(!capture_paths("iphone").any(|path| path == settings));
    assert!(capture_paths("iphone").any(|path| path == "agent/workspace_settings/initial"));
}
