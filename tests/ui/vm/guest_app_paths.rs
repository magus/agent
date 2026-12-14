use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

pub(super) fn mac_app() -> &'static Path {
    static APP: OnceLock<PathBuf> = OnceLock::new();
    APP.get_or_init(|| {
        let status = Command::new("./guest_require_desktop").status();
        assert!(
            status.is_ok_and(|s| s.success()),
            "Run Mac UI tests in the VM with tests/run.sh"
        );
        app("AGENT_TEST_MAC_APP", "Contents/MacOS/AgentApp")
    })
}

pub(super) fn simulator_app() -> PathBuf {
    app("AGENT_TEST_SIMULATOR_APP", "agent")
}

fn app(variable: &str, executable: &str) -> PathBuf {
    let path = std::env::var_os(variable).expect("Run UI tests in the VM with tests/run.sh");
    let bundle = PathBuf::from(path);
    assert!(
        bundle.is_absolute() && bundle.join(executable).is_file(),
        "Expected a built Agent.app at {}",
        bundle.display()
    );
    bundle
}
