use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

/// The workspace service runs separately from the Mac app and shares none of its files.
pub(super) fn service_directory() -> io::Result<PathBuf> {
    private_folder("Library/Application Support/AgentService")
}

/// Where `agent service device` reaches the running service.
pub(super) fn service_socket() -> io::Result<PathBuf> {
    Ok(service_directory()?.join("service.sock"))
}

pub(super) fn service_log() -> io::Result<PathBuf> {
    Ok(private_folder("Library/Logs/AgentService")?.join("service.log"))
}

fn private_folder(path: &str) -> io::Result<PathBuf> {
    let home = std::env::var_os("HOME").ok_or_else(|| io::Error::other("HOME is missing"))?;
    let path = PathBuf::from(home).join(path);
    fs::create_dir_all(&path)?;
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700))?;
    Ok(path)
}
