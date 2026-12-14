use super::gallery_index;
use std::time::Instant;
use std::{io, process::Command};

pub(super) fn compare(
    platform: &str,
    screen: &str,
    state: &str,
    variant: Option<&str>,
) -> io::Result<()> {
    let start = Instant::now();
    let result = Command::new("./compare")
        .args([platform, screen, state])
        .args(variant)
        .status()?;
    eprintln!("Compare {screen}/{state}: {:.2?}", start.elapsed());
    let status = if result.success() {
        gallery_index::Status::Matched
    } else {
        gallery_index::Status::Difference
    };
    gallery_index::record(platform, screen, state, status, variant)?;
    if !result.success() {
        return Err(io::Error::other("Snapshot comparison failed"));
    }
    Ok(())
}
