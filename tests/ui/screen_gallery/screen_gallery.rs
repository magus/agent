use super::{mac, simulator};
use std::{fs, io, path::Path};
mod gallery_test;
#[path = "runners/scenarios/scenarios.rs"]
mod scenarios;

#[path = "runners/macos.rs"]
mod macos;
#[path = "core/test_home.rs"]
mod test_home;

#[path = "core/compare/compare.rs"]
mod compare;
#[path = "core/capture/gallery_index.rs"]
mod gallery_index;
#[path = "runners/iphone.rs"]
mod iphone;
#[path = "core/start_isolated_service.rs"]
mod isolated_service;
#[path = "screens/agent/join_workspace/service.rs"]
mod join_workspace;
#[path = "screens/agent/secret_key/service.rs"]
mod secret_key;
#[path = "screens/agent/welcome/service.rs"]
mod welcome;
#[path = "screens/agent/workspace/service.rs"]
mod workspace;

type Column = &'static [(&'static str, &'static str, &'static str)];
type Flow = (&'static str, &'static str, &'static [Column]);

const WELCOME: Column = &[
    ("agent/welcome/initial", "Welcome", ""),
    ("agent/welcome/startup_error", "Service unavailable", ""),
];
const SECRET_KEY: Column = &[
    ("agent/secret_key/initial", "Before saved key", ""),
    ("agent/secret_key/ready", "After saved key", ""),
    ("agent/secret_key/created", "Create workspace success", ""),
    ("agent/secret_key/failed", "Create workspace failed", ""),
];
const JOIN_WORKSPACE: &[Column] = &[
    &[
        ("agent/join_workspace/initial", "Invite link input", ""),
        ("agent/join_workspace/key_input", "Secret key input", ""),
        (
            "agent/join_workspace/unavailable",
            "Invite lookup failed",
            "",
        ),
    ],
    &[
        (
            "agent/join_workspace/invite_partial",
            "Partial invite link",
            "",
        ),
        ("agent/join_workspace/key_partial", "Partial secret key", ""),
        (
            "agent/join_workspace/key_unavailable",
            "Secret key lookup failed",
            "",
        ),
    ],
    &[
        ("agent/join_workspace/invite", "Invite workspace", ""),
        ("agent/join_workspace/key", "Secret key workspace", ""),
    ],
    &[
        ("agent/join_workspace/failed", "Request access failed", ""),
        ("agent/join_workspace/key_failed", "Link device failed", ""),
    ],
];

// Fixed random UUID keeps the generated name stable across gallery runs.
const GALLERY_WORKSPACE_ID: &str = "94141740-8b4a-4f22-8521-d8051a7863e7";

const WORKSPACE: Column = &[
    ("agent/workspace/workspace_role_admin", "Admin", ""),
    ("agent/workspace/workspace_role_tool", "Tool only", ""),
    ("agent/workspace/workspace_role_none", "Neither role", ""),
];

const SECTIONS: &[(&str, &[Flow])] = &[(
    "Agent",
    &[
        ("welcome", "Welcome", &[WELCOME]),
        ("secret_key", "Secret key", &[SECRET_KEY]),
        ("join_workspace", "Join workspace", JOIN_WORKSPACE),
        ("workspace", "Workspace", &[WORKSPACE]),
    ],
)];

// Keep captures from completed steps even when a later assertion fails.
fn copy_captures(container: &Path, destination: &Path) -> io::Result<()> {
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
    Ok(())
}

fn check_entry_captures(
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
