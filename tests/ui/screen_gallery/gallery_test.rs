use super::test_home::TestHome;
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

#[test]
fn check_rejects_uncommitted_changes() -> io::Result<()> {
    let fixture = TestHome::new()?;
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

    fs::write(icon, "square.on.square")?;
    let check_stale = || -> io::Result<()> {
        let result = gallery("check")?;
        assert_eq!(result.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&result.stderr).contains("stale"));
        Ok(())
    };
    check_stale()?;
    git(&["add", "src"])?;
    check_stale()
}
