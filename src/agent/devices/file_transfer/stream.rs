use super::manifest::{Kind, Manifest};
use super::staging::{Staging, check_space};
use crate::devices::transport;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt, symlink};
use std::path::{Path, PathBuf};

pub(in crate::devices) const MANIFEST_LIMIT: usize = 4 * 1024 * 1024;
const CHUNK_SIZE: usize = 256 * 1024;

#[derive(Serialize, Deserialize)]
pub(crate) struct Receipt {
    pub path: PathBuf,
    pub size: u64,
    pub file_count: usize,
    pub sha256: String,
}

pub(in crate::devices) fn send_files(
    stream: &mut impl Write,
    root: &Path,
    manifest: &Manifest,
    check: &impl Fn() -> io::Result<()>,
) -> io::Result<()> {
    let mut hash = manifest.digest()?;
    for entry in &manifest.entries {
        if let Kind::File { size } = entry.kind {
            let path = entry_path(root, &entry.path);
            let mut file = OpenOptions::new()
                .read(true)
                .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
                .open(path)?;
            let metadata = file.metadata()?;
            if !metadata.is_file() || metadata.len() != size {
                return Err(io::Error::other("Source changed during transfer"));
            }
            copy_bytes(&mut file, stream, size, Some(&mut hash), |_| check())?;
        }
    }
    let digest = format!("{:x}", hash.finalize());
    transport::send(stream, &digest)
}

pub(in crate::devices) fn receive_files(
    stream: &mut (impl Read + Write),
    destination: &Path,
    staging_parent: &Path,
    reserve: u64,
    manifest: &Manifest,
    check: &impl Fn() -> io::Result<()>,
    publish: impl FnOnce(&Staging) -> io::Result<()>,
) -> io::Result<Receipt> {
    let (size, file_count) = manifest.validate()?;
    let parent = destination
        .parent()
        .ok_or_else(|| io::Error::other("Missing destination parent"))?;
    check_space(parent, size, reserve)?;
    let stage = Staging::create(staging_parent)?;
    transport::send(stream, &serde_json::json!({"ok":true}))?;
    let mut hash = manifest.digest()?;
    for entry in &manifest.entries {
        check()?;
        let path = entry_path(&stage.payload, &entry.path);
        match &entry.kind {
            Kind::Directory => fs::create_dir(&path)?,
            Kind::Link { target } => symlink(target, path)?,
            Kind::File { size } => {
                let mut file = File::create_new(&path)?;
                copy_bytes(stream, &mut file, *size, Some(&mut hash), |chunk_size| {
                    check()?;
                    check_space(parent, chunk_size as u64, reserve)
                })?;
                file.sync_all()?;
            }
        }
    }
    let expected: String = transport::receive_limited(stream, 128)?;
    let sha256 = format!("{:x}", hash.finalize());
    if sha256 != expected {
        return Err(io::Error::other("Transfer SHA-256 mismatch"));
    }
    // Resolve chains before publishing. A relative link can leave through another link.
    let root = stage.payload.canonicalize()?;
    for entry in &manifest.entries {
        if matches!(entry.kind, Kind::Link { .. }) {
            let target = stage.payload.join(&entry.path).canonicalize()?;
            if !target.starts_with(&root) {
                return Err(io::Error::other(
                    "Symbolic link resolves outside the transfer tree",
                ));
            }
        }
    }
    for entry in manifest.entries.iter().rev() {
        if !matches!(entry.kind, Kind::Link { .. }) {
            let path = entry_path(&stage.payload, &entry.path);
            fs::set_permissions(path, fs::Permissions::from_mode(entry.mode))?;
        }
    }
    check()?;
    check_space(parent, 0, reserve)?;
    publish(&stage)?;
    Ok(Receipt {
        path: destination.into(),
        size,
        file_count,
        sha256,
    })
}

fn entry_path(root: &Path, relative: &Path) -> PathBuf {
    if relative.as_os_str().is_empty() {
        root.to_owned()
    } else {
        root.join(relative)
    }
}

pub(in crate::devices) fn copy_bytes(
    reader: &mut impl Read,
    writer: &mut impl Write,
    mut remaining: u64,
    mut hash: Option<&mut Sha256>,
    check: impl Fn(usize) -> io::Result<()>,
) -> io::Result<()> {
    let mut buffer = vec![0u8; CHUNK_SIZE.min(remaining.try_into().unwrap_or(usize::MAX))];
    while remaining > 0 {
        let count = remaining.min(buffer.len() as u64) as usize;
        check(count)?;
        let chunk = &mut buffer[..count];
        reader.read_exact(chunk)?;
        writer.write_all(chunk)?;
        if let Some(hash) = hash.as_deref_mut() {
            hash.update(chunk);
        }
        remaining -= count as u64;
    }
    Ok(())
}
