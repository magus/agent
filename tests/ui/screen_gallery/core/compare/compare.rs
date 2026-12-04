use super::gallery_index;
use std::{io, path::Path, process::Command};

pub(super) fn compare(
    platform: &str,
    screen: &str,
    state: &str,
    variant: Option<&str>,
) -> io::Result<()> {
    use std::sync::OnceLock;
    static COMPARATOR: OnceLock<std::path::PathBuf> = OnceLock::new();
    let output = Path::new("target/screen-gallery");
    let binary = COMPARATOR.get_or_init(|| {
        let path = output.join("compare");
        let result = Command::new("swiftc")
            .args([
                "-O",
                "tests/ui/screen_gallery/core/compare/compare.swift",
                "-o",
            ])
            .arg(&path)
            .status()
            .expect("launch swiftc");
        assert!(result.success(), "Could not build the image comparator");
        path
    });
    let result = Command::new(binary)
        .args([platform, screen, state])
        .args(variant)
        .status()?;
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
