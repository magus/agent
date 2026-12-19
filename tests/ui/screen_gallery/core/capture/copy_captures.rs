use super::sections::capture_paths;
use std::{fs, io, path::Path};

// Keep captures from completed steps even when a later assertion fails.
pub(super) fn copy_captures(
    platform: &str,
    container: &Path,
    destination: &Path,
) -> io::Result<()> {
    let captures = container.join("Documents/gallery");
    if !captures.exists() {
        return Ok(());
    }

    let status = std::process::Command::new("/usr/bin/ditto")
        .arg(&captures)
        .arg(destination)
        .status()?;
    if !status.success() {
        return Err(io::Error::other(format!(
            "Copy {}: {status}",
            captures.display()
        )));
    }

    check_registration(&captures, &captures, platform)
}

// Check only files from XCTest. The report folder also holds references and diffs.
fn check_registration(root: &Path, directory: &Path, platform: &str) -> io::Result<()> {
    let expected = format!("{platform}.png");
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            check_registration(root, &path, platform)?;
            continue;
        }
        if path.extension().is_none_or(|ext| ext != "png") {
            continue;
        }

        let relative = path.strip_prefix(root).unwrap();
        let state = relative.parent().unwrap();
        let registered = capture_paths(platform).any(|registered| state == Path::new(registered));
        if !registered {
            return Err(io::Error::other(format!(
                "Unregistered gallery capture: {}. Correct the save call or add {} to \
                 tests/ui/screen_gallery/core/capture/sections.rs.",
                relative.display(),
                state.display()
            )));
        }

        if entry.file_name() != expected.as_str() {
            return Err(io::Error::other(format!(
                "Unexpected gallery image: {}. Expected {expected}.",
                relative.display()
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "copy_captures_test.rs"]
mod copy_captures_test;
