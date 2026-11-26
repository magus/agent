use std::ffi::CString;
use std::fs;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};

pub(in crate::devices) struct Staging {
    directory: PathBuf,
    pub payload: PathBuf,
}

impl Staging {
    pub fn create(parent: &Path) -> io::Result<Self> {
        let directory = parent.join(format!(".agent-copy-{}", uuid::Uuid::new_v4()));
        fs::DirBuilder::new().mode(0o700).create(&directory)?;
        Ok(Self {
            payload: directory.join("payload"),
            directory,
        })
    }

    pub fn publish(&self, destination: &Path, overwrite: bool) -> io::Result<()> {
        let source = CString::new(self.payload.as_os_str().as_bytes())?;
        let destination = CString::new(destination.as_os_str().as_bytes())?;
        let rename = |flags| {
            // Both paths are NUL-terminated and remain alive through the syscall.
            let result = unsafe { libc::renamex_np(source.as_ptr(), destination.as_ptr(), flags) };
            if result == 0 {
                Ok(())
            } else {
                Err(io::Error::last_os_error())
            }
        };
        match rename(libc::RENAME_EXCL) {
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists && overwrite => {
                rename(libc::RENAME_SWAP)
            }
            result => result,
        }
    }
}

impl Drop for Staging {
    fn drop(&mut self) {
        // A replaced directory or partially finalized payload may have read-only subdirectories.
        if fs::remove_dir_all(&self.directory).is_err() {
            make_removable(&self.directory);
            let _ = fs::remove_dir_all(&self.directory);
        }
    }
}

fn make_removable(path: &Path) {
    if !fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_dir()) {
        return;
    }
    let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o700));
    if let Ok(entries) = fs::read_dir(path) {
        for child in entries.flatten() {
            make_removable(&child.path());
        }
    }
}

pub(super) fn check_space(parent: &Path, bytes: u64, reserve: u64) -> io::Result<()> {
    let path = CString::new(parent.as_os_str().as_bytes())?;
    let mut stats = std::mem::MaybeUninit::uninit();
    // statvfs initializes stats on success.
    if unsafe { libc::statvfs(path.as_ptr(), stats.as_mut_ptr()) } != 0 {
        return Err(io::Error::last_os_error());
    }
    let stats = unsafe { stats.assume_init() };
    let available = (stats.f_bavail as u64).saturating_mul(stats.f_frsize);
    if available < bytes.saturating_add(reserve) {
        return Err(io::Error::other(format!(
            "Insufficient free space for {bytes} bytes and a {reserve}-byte reserve"
        )));
    }
    Ok(())
}
