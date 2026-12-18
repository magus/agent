use sha2::{Digest, Sha256};
use std::{io, process::Output};

pub(super) fn copied_key_verifier(clipboard: Output) -> io::Result<String> {
    if !clipboard.status.success() {
        return Err(io::Error::other("Could not read test clipboard"));
    }

    let text = std::str::from_utf8(&clipboard.stdout).map_err(io::Error::other)?;
    let key = text.trim_end();

    if key.len() != 22 {
        return Err(io::Error::other(format!(
            "Expected 22 bytes in the copied key, got {}",
            key.len()
        )));
    }

    Ok(format!("{:x}", Sha256::digest(key.as_bytes())))
}
