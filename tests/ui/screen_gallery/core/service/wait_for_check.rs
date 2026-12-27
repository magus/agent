use std::time::{Duration, Instant};
use std::{io, path::Path};

// Release each reply when XCTest finishes its checks, even on a slow VM.
pub(super) fn wait_for_check(runner: &Path, name: &str) -> io::Result<()> {
    let marker = runner.join("Documents").join(format!("{name}.checked"));
    let start = Instant::now();
    while !marker.is_file() {
        if start.elapsed() >= Duration::from_secs(20) {
            return Err(io::Error::other(format!("Missing loading check: {name}")));
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    Ok(())
}
