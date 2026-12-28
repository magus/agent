use super::manifest::Manifest;
use super::stream::{MANIFEST_LIMIT, receive_files, send_files};
use super::stream_request::StreamRequest;
use crate::devices::transport;
use serde_json::json;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::RwLock;

/// Where one side of a transfer may read and write.
pub(in crate::devices) enum FilePlace<'a> {
    /// A Mac with tools takes absolute paths.
    Anywhere,
    /// Everything else stays inside one folder. Readers never see a half-replaced item.
    Folder {
        path: PathBuf,
        changes: &'a RwLock<()>,
    },
}

/// Handles one side of a transfer on the device that holds the files.
pub(in crate::devices) fn serve_transfer(
    channel: &mut (impl Read + Write),
    place: &FilePlace,
    request: StreamRequest,
    check: &impl Fn() -> io::Result<()>,
) -> io::Result<()> {
    let result = (|| {
        check()?;
        match request {
            StreamRequest::Read { path } => {
                let _reader = place.changes().map(|changes| changes.read().unwrap());
                let path = place.resolve(&path)?;
                let manifest = Manifest::scan(&path)?;
                let header = json!({"ok":true,"result":manifest});
                if serde_json::to_vec(&header)?.len() > MANIFEST_LIMIT {
                    return Err(io::Error::other("Transfer manifest is too large"));
                }
                transport::send(channel, &header)?;
                send_files(channel, &path, &manifest, check)?;
                Ok(None)
            }
            StreamRequest::Write {
                path,
                overwrite,
                manifest,
            } => {
                let destination = place.resolve(&path)?;
                if !overwrite && destination.symlink_metadata().is_ok() {
                    return Err(io::Error::new(
                        io::ErrorKind::AlreadyExists,
                        "Destination already exists",
                    ));
                }
                // Confined peers cannot address a partial transfer or an old, swapped-out tree.
                let staged_beside = match place {
                    FilePlace::Anywhere => &destination,
                    FilePlace::Folder { path, .. } => path,
                };
                let staging_parent = staged_beside
                    .parent()
                    .ok_or_else(|| io::Error::other("Missing destination parent"))?;
                let reserve = match std::env::var("AGENT_TRANSFER_RESERVE_BYTES") {
                    Ok(value) => value
                        .parse()
                        .map_err(|_| io::Error::other("Invalid transfer reserve"))?,
                    Err(_) => 5_000_000_000,
                };
                let receipt = receive_files(
                    channel,
                    &destination,
                    staging_parent,
                    reserve,
                    &manifest,
                    check,
                    |stage| {
                        let _writer = place.changes().map(|changes| changes.write().unwrap());
                        check()?;
                        if place.resolve(&path)? != destination {
                            return Err(io::Error::other(
                                "Destination parent changed during transfer",
                            ));
                        }
                        stage.publish(&destination, overwrite)
                    },
                )?;
                Ok(Some(receipt))
            }
        }
    })();
    match result {
        Ok(None) => Ok(()),
        Ok(Some(receipt)) => transport::send(channel, &json!({"ok":true,"result":receipt})),
        Err(error) => transport::send(channel, &json!({"ok":false,"error":error.to_string()})),
    }
}

impl FilePlace<'_> {
    fn changes(&self) -> Option<&RwLock<()>> {
        match self {
            Self::Anywhere => None,
            Self::Folder { changes, .. } => Some(changes),
        }
    }

    fn resolve(&self, path: &Path) -> io::Result<PathBuf> {
        if path.file_name().is_none() {
            return Err(io::Error::other("Choose a file or directory path"));
        }
        let Self::Folder { path: folder, .. } = self else {
            if !path.is_absolute() {
                return Err(io::Error::other("Use an absolute path on a Mac"));
            }
            return Ok(path.into());
        };

        fs::create_dir_all(folder)?;
        let folder = folder.canonicalize()?;
        let mut resolved = folder.clone();
        for component in path.components() {
            match component {
                Component::RootDir => continue,
                Component::Normal(name) => resolved.push(name),
                _ => {
                    return Err(io::Error::other(
                        "Path must stay inside the transfers folder",
                    ));
                }
            }
        }
        let parent = resolved.parent().unwrap().canonicalize()?;
        if !parent.starts_with(&folder) {
            return Err(io::Error::other("Path leaves the transfers folder"));
        }
        Ok(parent.join(resolved.file_name().unwrap()))
    }
}
