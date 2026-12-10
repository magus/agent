use super::{mac, simulator};
use std::{fs, io, path::Path};
mod gallery_test;
mod mac_ui;

#[path = "core/compare/compare.rs"]
mod compare;
#[path = "screens/agent/save_key/create_attempts.rs"]
mod create_attempts;
#[path = "core/capture/gallery_index.rs"]
mod gallery_index;
#[path = "core/capture/iphone.rs"]
mod iphone;
#[path = "core/start_isolated_service.rs"]
mod isolated_service;
#[path = "screens/agent/splash/welcome_service.rs"]
mod welcome_service;

type Column = &'static [(&'static str, &'static str, &'static str)];
type Flow = (&'static str, &'static str, &'static [Column]);

const WELCOME: Column = &[
    ("agent/splash/initial", "Welcome", ""),
    ("agent/splash/startup_error", "Service unavailable", ""),
];
const SAVE_KEY: Column = &[
    ("agent/save_key/initial", "Before saved key", ""),
    ("agent/save_key/ready", "After saved key", ""),
    ("agent/save_key/created", "Create workspace success", ""),
    ("agent/save_key/failed", "Create workspace failed", ""),
];
const SECTIONS: &[(&str, &[Flow])] = &[(
    "Agent",
    &[
        ("splash", "Welcome", &[WELCOME]),
        ("save_key", "Secret key", &[SAVE_KEY]),
    ],
)];

fn check_entry_captures(
    platform: &str,
    capture: impl FnOnce(&Path) -> io::Result<()> + std::panic::UnwindSafe,
) -> io::Result<()> {
    let directory = gallery_index::output_dir();
    let states = WELCOME.iter().chain(SAVE_KEY);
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
                "Missing {platform} {path} capture"
            )));
        }
    }

    match capture_result {
        Ok(result) => result.and(comparison),
        Err(panic) => std::panic::resume_unwind(panic),
    }
}
