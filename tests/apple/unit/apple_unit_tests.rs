use std::process::Command;

#[test]
fn single_line_toast() {
    check(&[
        "src/clients/apple/shared/interaction.swift",
        "src/clients/apple/shared/toast/ToastPresenter.swift",
        "src/clients/apple/shared/toast/ToastView.swift",
        "tests/apple/unit/single_line_toast.swift",
    ]);
}

#[test]
fn debug_dock() {
    check(&[
        "src/clients/apple/debug/DebugDock.swift",
        "tests/apple/unit/debug_dock.swift",
    ]);
}

#[test]
fn desktop_restart_delay() {
    check(&[
        "src/clients/apple/macos/DesktopRestartDelay.swift",
        "tests/apple/unit/desktop_restart_delay.swift",
    ]);
}

#[test]
fn vm_recovery() {
    let output = Command::new("/bin/bash")
        .arg("tests/ui/vm/host_test.sh")
        .output()
        .unwrap();

    let diagnostic = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "VM recovery failed: {diagnostic}");
}

fn check(sources: &[&str]) {
    let executable = std::env::temp_dir().join(format!("agent-check-{}", uuid::Uuid::new_v4()));
    let compile = Command::new("swiftc")
        .args(sources)
        .arg("-o")
        .arg(&executable)
        .status()
        .unwrap();
    assert!(
        compile.success(),
        "Swift compilation failed for {sources:?}"
    );
    let result = Command::new(&executable).status();
    std::fs::remove_file(&executable).unwrap();
    assert!(
        result.unwrap().success(),
        "Swift check failed for {sources:?}"
    );
}
