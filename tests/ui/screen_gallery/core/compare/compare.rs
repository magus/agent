use super::gallery_index;
use std::time::Instant;
use std::{io, process::Command};

pub(super) fn compare(
    platform: &str,
    screen: &str,
    state: &str,
    variant: Option<&str>,
) -> io::Result<()> {
    use std::sync::OnceLock;
    static COMPARATOR: OnceLock<std::path::PathBuf> = OnceLock::new();
    let output = gallery_index::output_dir();
    let binary = COMPARATOR.get_or_init(|| {
        if platform == "macos" {
            return "./compare".into();
        }

        let path = output.join("compare");
        let start = Instant::now();
        let result = Command::new("swiftc")
            .args([
                "-O",
                "tests/ui/screen_gallery/core/compare/compare.swift",
                "-o",
            ])
            .arg(&path)
            .status()
            .expect("launch swiftc");
        eprintln!("Build comparator: {:.2?}", start.elapsed());
        assert!(result.success(), "Could not build the image comparator");
        path
    });
    let start = Instant::now();
    let result = Command::new(binary)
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
