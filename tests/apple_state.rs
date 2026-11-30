use std::process::Command;

#[test]
fn desktop_restart_delay() {
    check(&[
        "src/clients/apple/macos/DesktopRestartDelay.swift",
        "tests/desktop_restart_delay/desktop_restart_delay.swift",
    ]);
}

#[test]
fn chat_drafts() {
    check(&[
        "src/clients/apple/shared/bridge/AgentPreferences.swift",
        "src/clients/apple/shared/chat/ChatDrafts.swift",
        "src/clients/apple/tests/ChatDraftsTests.swift",
    ]);
}

#[test]
fn workspace_errors() {
    check(&[
        "src/clients/apple/shared/chat/WorkspaceErrors.swift",
        "tests/workspace_errors/workspace_errors.swift",
    ]);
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
