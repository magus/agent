use super::device_service::DeviceService;
use super::remote_request::response;
use crate::devices::file_transfer::{
    MANIFEST_LIMIT, Manifest, StreamRequest, receive_files, send_files,
};
use crate::devices::transport;
use serde_json::json;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};

impl DeviceService {
    pub(super) fn serve_transfer(
        &self,
        channel: &mut (impl Read + Write),
        peer: Option<&str>,
        transfer_directory: Option<&Path>,
        request: StreamRequest,
    ) -> io::Result<()> {
        let check = || {
            if let Some(id) = peer {
                let store = self.store.lock().unwrap();
                if !store
                    .peer_list
                    .iter()
                    .any(|peer| peer.may_control_us && peer.device.id() == id)
                {
                    return Err(io::Error::new(
                        io::ErrorKind::PermissionDenied,
                        "Device is not authorized",
                    ));
                }
            }
            Ok(())
        };
        let result = (|| {
            check()?;
            match request {
                StreamRequest::Read { path } => {
                    let _reader = (!self.runs_tools()).then(|| self.transfers.read().unwrap());
                    let path = self.transfer_path(&path, transfer_directory)?;
                    let manifest = Manifest::scan(&path)?;
                    let header = json!({"ok":true,"result":manifest});
                    if serde_json::to_vec(&header)?.len() > MANIFEST_LIMIT {
                        return Err(io::Error::other("Transfer manifest is too large"));
                    }
                    transport::send(channel, &header)?;
                    send_files(channel, &path, &manifest, &check)?;
                    Ok(None)
                }
                StreamRequest::Write {
                    path,
                    overwrite,
                    manifest,
                } => {
                    let destination = self.transfer_path(&path, transfer_directory)?;
                    if !overwrite && destination.symlink_metadata().is_ok() {
                        return Err(io::Error::new(
                            io::ErrorKind::AlreadyExists,
                            "Destination already exists",
                        ));
                    }
                    // Confined peers cannot address a partial transfer or an old, swapped-out tree.
                    let transfers;
                    let staged_beside = if self.runs_tools() {
                        &destination
                    } else {
                        transfers = self.transfers_folder(transfer_directory)?;
                        &transfers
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
                        &check,
                        |stage| {
                            let _writer =
                                (!self.runs_tools()).then(|| self.transfers.write().unwrap());
                            check()?;
                            if self.transfer_path(&path, transfer_directory)? != destination {
                                return Err(io::Error::other(
                                    "Destination parent changed during transfer",
                                ));
                            }
                            stage.publish(&destination, overwrite)
                        },
                    )?;
                    Ok(Some(serde_json::to_value(receipt)?))
                }
            }
        })();
        match result {
            Ok(None) => Ok(()),
            Ok(Some(value)) => transport::send(channel, &response(Ok(value))),
            Err(error) => transport::send(channel, &response(Err(error))),
        }
    }

    fn transfer_path(&self, path: &Path, transfer_directory: Option<&Path>) -> io::Result<PathBuf> {
        if path.file_name().is_none() {
            return Err(io::Error::other("Choose a file or directory path"));
        }
        if self.runs_tools() {
            if !path.is_absolute() {
                return Err(io::Error::other(
                    "An execution device needs an absolute path",
                ));
            }
            return Ok(path.into());
        }

        let directory = self.transfers_folder(transfer_directory)?;
        fs::create_dir_all(&directory)?;
        let directory = directory.canonicalize()?;
        let mut resolved = directory.clone();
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
        if !parent.starts_with(&directory) {
            return Err(io::Error::other("Path leaves the transfers folder"));
        }
        Ok(parent.join(resolved.file_name().unwrap()))
    }

    fn transfers_folder(&self, workspace_transfers: Option<&Path>) -> io::Result<PathBuf> {
        if let Some(folder) = workspace_transfers {
            return Ok(folder.into());
        }
        // The service keeps files only inside a workspace.
        self.store_path
            .as_ref()
            .map(|path| path.with_file_name("transfers"))
            .ok_or_else(|| io::Error::other("Choose a workspace for this transfer"))
    }
}
