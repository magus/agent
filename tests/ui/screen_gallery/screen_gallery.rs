use super::{mac, simulator};
use std::{fs, io, path::Path};
mod mac_ui;

#[path = "core/compare/compare.rs"]
mod compare;
#[path = "viewer/gallery_index.rs"]
mod gallery_index;
#[path = "core/capture/iphone.rs"]
mod iphone;

// Read each flow left to right. The first state is primary. Alternatives follow it in the same column.
type Column = &'static [(&'static str, &'static str, &'static str)];
type Flow = (&'static str, &'static str, &'static [Column]);

const SECTIONS: &[(&str, &[Flow])] = &[(
    "Agent",
    &[(
        "splash",
        "Splash",
        &[&[("agent/splash/initial", "Splash", "")]],
    )],
)];

fn check_splash_capture(
    platform: &str,
    capture: impl FnOnce(&Path) -> io::Result<()>,
) -> io::Result<()> {
    let screen = "agent/splash";
    let state = "initial";
    let directory = gallery_index::output_dir().join(screen).join(state);
    fs::create_dir_all(&directory)?;
    let image = directory.join(format!("{platform}.png"));

    if let Err(error) = capture(&image) {
        gallery_index::record(
            platform,
            screen,
            state,
            gallery_index::Status::MissingCapture,
            None,
        )?;
        return Err(error);
    }
    compare::compare(platform, screen, state, None)
}
