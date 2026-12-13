use std::{io, path::Path};

// Keep captures from completed steps even when a later assertion fails.
pub(super) fn copy_captures(container: &Path, destination: &Path) -> io::Result<()> {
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
