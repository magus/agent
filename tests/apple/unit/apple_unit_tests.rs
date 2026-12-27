use std::process::Command;

#[test]
fn app_state() {
    check(&[
        "src/clients/apple/shared/AppState.swift",
        "src/clients/apple/shared/screens/workspace/WorkspaceState.swift",
        "src/clients/apple/shared/screens/workspace/WorkspaceMembership.swift",
        "src/clients/apple/shared/screens/workspaces/WorkspaceList.swift",
        "src/clients/apple/shared/screens/clients/ClientList.swift",
        "src/clients/apple/shared/screens/devices/DeviceList.swift",
        "src/clients/apple/shared/screens/devices/DeviceEdit.swift",
        "src/clients/apple/shared/screens/devices/DeviceRequests.swift",
        "tests/apple/unit/app_state.swift",
    ]);
}

#[test]
fn client_list() {
    check(&[
        "src/clients/apple/shared/screens/clients/ClientList.swift",
        "tests/apple/unit/client_list.swift",
    ]);
}

#[test]
fn device_list() {
    check(&[
        "src/clients/apple/shared/screens/devices/DeviceList.swift",
        "src/clients/apple/shared/screens/devices/DeviceEdit.swift",
        "tests/apple/unit/device_list.swift",
    ]);
}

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
fn welcome_motion() {
    check(&[
        "src/clients/apple/shared/screens/welcome/animation/WelcomeOrbit.swift",
        "src/clients/apple/shared/screens/welcome/animation/WelcomePlayback.swift",
        "src/clients/apple/shared/screens/welcome/animation/WelcomePose.swift",
        "src/clients/apple/shared/screens/welcome/animation/WelcomeRipple.swift",
        "src/clients/apple/shared/screens/welcome/animation/WelcomeTiming.swift",
        "src/clients/apple/shared/screens/welcome/animation/WelcomeTouch.swift",
        "src/clients/apple/shared/screens/welcome/core/WelcomeLayout.swift",
        "src/clients/apple/shared/screens/welcome/rendering/WelcomeRenderer.swift",
        "src/clients/apple/shared/screens/welcome/rendering/WelcomeScene.swift",
        "tests/apple/unit/welcome_motion.swift",
    ]);
}

#[test]
fn window_frame() {
    check(&[
        "tests/ui/screen_gallery/core/xctest/macos/WindowFrame.swift",
        "tests/apple/unit/window_frame.swift",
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
