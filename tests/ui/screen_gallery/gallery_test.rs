use super::sections::{IPHONE_ONLY, MAC_ONLY, SECTIONS, capture_paths};
use super::temp_dir::TempDir;
use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

#[test]
fn every_screen_requires_captures_on_its_supported_platforms() {
    let mac_path_set = capture_paths("macos").collect::<BTreeSet<_>>();
    let iphone_path_set = capture_paths("iphone").collect::<BTreeSet<_>>();

    for (_, flow_list) in SECTIONS {
        for (name, _, column_list) in *flow_list {
            let requires_iphone = !MAC_ONLY.contains(name);
            for (path, _, _) in column_list.iter().copied().flatten() {
                assert_eq!(
                    mac_path_set.contains(path),
                    !IPHONE_ONLY.contains(path),
                    "{path}"
                );
                assert_eq!(iphone_path_set.contains(path), requires_iphone, "{path}");
            }
        }
    }
}

#[test]
fn check_rejects_uncommitted_changes() -> io::Result<()> {
    let fixture = TempDir::new()?;
    let root = &fixture.0;
    let cli = Path::new("tests/ui/screen_gallery/gallery.py");
    let build_inputs = Path::new("packaging/apple/build_inputs.py");
    for file in [cli, build_inputs] {
        let destination = root.join(file);
        fs::create_dir_all(destination.parent().unwrap())?;
        fs::copy(file, destination)?;
    }

    let git = |args: &[&str]| -> io::Result<()> {
        let status = Command::new("git").current_dir(root).args(args).status()?;
        assert!(status.success(), "git {args:?} exited {status}");
        Ok(())
    };
    git(&["init", "--quiet"])?;
    fs::create_dir(root.join("src"))?;
    let icon = root.join("src/CopyFeedbackIcon.swift");
    fs::write(&icon, "doc.on.doc")?;
    git(&["add", "src"])?;

    let gallery = |command| {
        Command::new("python3")
            .current_dir(root)
            .arg(cli)
            .arg(command)
            .output()
    };
    let source_id = gallery("source-id")?;
    assert!(source_id.status.success());
    let source_id = String::from_utf8(source_id.stdout).map_err(io::Error::other)?;
    let report = serde_json::json!({ "source_fingerprint": source_id.trim() });
    let directory = root.join(".scratch/gallery");
    fs::create_dir_all(&directory)?;
    fs::write(
        directory.join("report.js"),
        format!("window.gallery_report = {report};"),
    )?;
    assert!(gallery("check")?.status.success());

    let check_stale = || -> io::Result<()> {
        let result = gallery("check")?;
        assert_eq!(result.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&result.stderr).contains("stale"));
        Ok(())
    };

    for input in [
        "tests/apple/iphone/device.json",
        "tests/ui/screen_gallery/core/xctest/macos/WindowFrame.swift",
        "tests/core/monitor_host.py",
        "tests/ui/vm/vm.sh",
        "tests/ui/vm/vm_app_paths.rs",
        "tests/ui/vm/host_build_tests.sh",
        "tests/ui/vm/host_vm_prepare.sh",
    ] {
        let path = root.join(input);
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(&path, "changed")?;
        check_stale()?;
        fs::remove_file(path)?;
    }
    assert!(gallery("check")?.status.success());

    fs::write(icon, "square.on.square")?;
    check_stale()?;
    git(&["add", "src"])?;
    check_stale()
}
