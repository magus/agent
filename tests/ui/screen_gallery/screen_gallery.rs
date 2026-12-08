use super::{mac, simulator};
use std::{fs, io, path::Path};
mod mac_ui;

#[path = "core/compare/compare.rs"]
mod compare;
#[path = "core/start_isolated_service.rs"]
mod isolated_service;
#[path = "viewer/gallery_index.rs"]
mod gallery_index;
#[path = "core/capture/iphone.rs"]
mod iphone;
#[path = "screens/agent/splash/welcome_service.rs"]
mod welcome_service;

type Column = &'static [(&'static str, &'static str, &'static str)];
type Flow = (&'static str, &'static str, &'static [Column]);

const SECTIONS: &[(&str, &[Flow])] = &[(
    "Agent",
    &[(
        "splash",
        "Welcome",
        &[&[
            ("agent/splash/initial", "Welcome", ""),
            ("agent/splash/startup_error", "Service unavailable", ""),
        ]],
    )],
)];

fn check_splash_capture(
    platform: &str,
    capture: impl FnOnce(&Path) -> io::Result<()>,
) -> io::Result<()> {
    let screen = "agent/splash";
    let directory = gallery_index::output_dir().join(screen);
    let states = ["initial", "startup_error"];
    for state in states {
        fs::create_dir_all(directory.join(state))?;
    }

    let capture_result = capture(&directory);
    let mut comparison = Ok(());
    for state in states {
        if directory
            .join(state)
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
                "Missing {platform} {state} capture"
            )));
        }
    }

    capture_result.and(comparison)
}
