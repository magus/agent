use std::fs;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, MetadataExt};
use std::path::{Path, PathBuf};

pub(super) fn admin_socket_path(runtime_dir: &Path) -> io::Result<PathBuf> {
    let path = runtime_dir.join("devices.sock");
    let address: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    if path.as_os_str().as_bytes().len() < address.sun_path.len() {
        return Ok(path);
    }

    // Darwin limits the socket address length independently of the data directory.
    let uid = unsafe { libc::geteuid() };
    let short_directory = Path::new("/tmp").join(format!("com.iamnoah.agent-{uid}"));
    match fs::DirBuilder::new().mode(0o700).create(&short_directory) {
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        result => result?,
    }
    let metadata = fs::symlink_metadata(&short_directory)?;
    if !metadata.is_dir() || metadata.uid() != uid || metadata.mode() & 0o077 != 0 {
        return Err(io::Error::other("Invalid local socket directory"));
    }

    let runtime = fs::metadata(runtime_dir)?;
    Ok(short_directory.join(format!("{:x}-{:x}.sock", runtime.dev(), runtime.ino())))
}
