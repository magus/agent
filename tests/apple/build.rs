use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

pub(super) fn mac_app() -> &'static Path {
    static APP: OnceLock<Result<PathBuf, String>> = OnceLock::new();
    APP.get_or_init(|| build("macos")).as_deref().unwrap()
}

pub(super) fn simulator_app() -> &'static Path {
    static APP: OnceLock<Result<PathBuf, String>> = OnceLock::new();
    APP.get_or_init(|| build("simulator")).as_deref().unwrap()
}

fn build(platform: &str) -> Result<PathBuf, String> {
    // Both packaging commands write the same icon and Markdown renderer.
    static PACKAGING: Mutex<()> = Mutex::new(());
    let _packaging = PACKAGING.lock().unwrap();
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
