use super::{compare, gallery_index, runner, sections::capture_paths};
use std::{fs, io, path::Path};

pub(super) fn verify_captures(
    platform: &str,
    capture: impl FnOnce(&Path) -> io::Result<()> + std::panic::UnwindSafe,
) -> io::Result<()> {
    let directory = gallery_index::output_dir();
    clear_previous_captures(&directory, platform)?;

    // Report completed captures even if a later UI assertion failed.
    let result = std::panic::catch_unwind(|| capture(&directory));
    if matches!(result, Ok(Ok(()))) {
        // Tells tests/run.sh that a later failure is only a screen to review.
        fs::write(directory.join("passed"), [])?;
    }
    let focused = runner::focused_scenario().is_some();
    let comparison = compare_captures(&directory, platform, focused);

    match result {
        Ok(outcome) => outcome.and(comparison),
        Err(panic) => std::panic::resume_unwind(panic),
    }
}

fn clear_previous_captures(directory: &Path, platform: &str) -> io::Result<()> {
    for path in capture_paths(platform) {
        let state_dir = directory.join(path);
        for suffix in ["png", "key.json"] {
            let previous = state_dir.join(format!("{platform}.{suffix}"));
            match fs::remove_file(previous) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error),
            }
        }
    }
    Ok(())
}

fn compare_captures(directory: &Path, platform: &str, focused: bool) -> io::Result<()> {
    let filename = format!("{platform}.png");
    let (captured, missing): (Vec<_>, Vec<_>) =
        capture_paths(platform).partition(|path| directory.join(path).join(&filename).is_file());

    let mut result = check_coverage(&captured, &missing, platform, focused);
    for path in captured {
        let (screen, state) = path.rsplit_once('/').unwrap();
        result = result.and(compare::compare(platform, screen, state, None));
    }

    if !focused {
        for path in missing {
            let (screen, state) = path.rsplit_once('/').unwrap();
            gallery_index::record(
                platform,
                screen,
                state,
                gallery_index::Status::MissingCapture,
                None,
            )?;
        }
    }
    result
}

fn check_coverage(
    captured: &[&str],
    missing: &[&str],
    platform: &str,
    focused: bool,
) -> io::Result<()> {
    if focused {
        if captured.is_empty() {
            return Err(io::Error::other("No gallery images captured"));
        }
    } else if let Some(path) = missing.first() {
        return Err(io::Error::other(format!(
            "Missing gallery capture: {path}/{platform}.png"
        )));
    }
    Ok(())
}

#[cfg(test)]
#[path = "verify_captures_test.rs"]
mod verify_captures_test;
