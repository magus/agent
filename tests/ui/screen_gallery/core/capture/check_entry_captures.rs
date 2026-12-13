use super::{compare, gallery_index, sections::SECTIONS};
use std::{fs, io, path::Path};

pub(super) fn check_entry_captures(
    platform: &str,
    capture: impl FnOnce(&Path) -> io::Result<()> + std::panic::UnwindSafe,
) -> io::Result<()> {
    let directory = gallery_index::output_dir();
    let states = SECTIONS
        .iter()
        .flat_map(|(_, flows)| flows.iter())
        .flat_map(|(_, _, columns)| columns.iter())
        .flat_map(|column| column.iter());
    for (path, _, _) in states.clone() {
        let state_dir = directory.join(path);
        fs::create_dir_all(&state_dir)?;
        // Focused runs can reuse an output directory. Only compare images from this run.
        for suffix in ["png", "key.json"] {
            let previous = state_dir.join(format!("{platform}.{suffix}"));
            match fs::remove_file(previous) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error),
            }
        }
    }

    let capture_result = std::panic::catch_unwind(|| capture(&directory));
    let mut comparison = Ok(());
    for (path, _, _) in states {
        let (screen, state) = path.rsplit_once('/').unwrap();
        if directory
            .join(path)
            .join(format!("{platform}.png"))
            .is_file()
        {
            comparison = comparison.and(compare::compare(platform, screen, state, None));
        } else {
            gallery_index::record(
                platform,
                screen,
                state,
                gallery_index::Status::MissingCapture,
                None,
            )?;
            comparison = Err(io::Error::other(format!(
                "Missing gallery capture: {path}/{platform}.png"
            )));
        }
    }

    match capture_result {
        Ok(result) => result.and(comparison),
        Err(panic) => std::panic::resume_unwind(panic),
    }
}
