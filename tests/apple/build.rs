use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::time::Instant;

pub(super) fn mac_app() -> &'static Path {
    require_tests_desktop();
    static APP: OnceLock<Result<PathBuf, String>> = OnceLock::new();
    APP.get_or_init(|| app("macos", "AGENT_TEST_MAC_APP"))
        .as_deref()
        .unwrap()
}

pub(super) fn simulator_app() -> &'static Path {
    static APP: OnceLock<Result<PathBuf, String>> = OnceLock::new();
    APP.get_or_init(|| app("simulator", "AGENT_TEST_SIMULATOR_APP"))
        .as_deref()
        .unwrap()
}

pub(super) fn require_tests_desktop() {
    // static SESSION: OnceLock<bool> = OnceLock::new();
    // let isolated = SESSION.get_or_init(|| {
    //     Command::new("swift")
    //         .arg("tests/ui/worker/require_background_desktop.swift")
    //         .status()
    //         .is_ok_and(|status| status.success())
    // });
    // assert!(*isolated, "Run UI tests with tests/run.sh");
}

fn app(platform: &str, bundle_variable: &str) -> Result<PathBuf, String> {
    if let Some(path) = std::env::var_os(bundle_variable) {
        let bundle = PathBuf::from(path);
        let executable = if platform == "macos" {
            "Contents/MacOS/AgentApp"
        } else {
            "agent"
        };
        if !bundle.is_absolute() || !bundle.join(executable).is_file() {
            return Err(format!(
                "Expected a built Agent.app at {}",
                bundle.display()
            ));
        }
        return Ok(bundle);
    }

    let start = Instant::now();
    let status = Command::new("python3")
        .args(["packaging/apple/build.py", platform])
        .status()
        .map_err(|error| error.to_string())?;
    if !status.success() {
        return Err(format!("{platform} app build failed with {status}"));
    }
    eprintln!("{platform} app ready in {:.2?}", start.elapsed());
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(".build/native")
        .join(platform)
        .join("Agent.app");
    Ok(path)
}
