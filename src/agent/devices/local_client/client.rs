use super::local_request::LocalRequest;
use crate::devices::transport;
use serde_json::Value;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;
use std::{fs, io};

pub(crate) fn run_client(path: &str) -> io::Result<()> {
    run_client_at(path, &crate::platform::runtime_dir()?)
}

pub(crate) fn run_client_at(path: &str, runtime_dir: &Path) -> io::Result<()> {
    let request: LocalRequest = serde_json::from_slice(&fs::read(path)?)?;
    run_request(request, runtime_dir)
}

pub(crate) fn run_copy(path: &str) -> io::Result<()> {
    run_copy_at(path, &crate::platform::runtime_dir()?)
}

fn run_copy_at(path: &str, runtime_dir: &Path) -> io::Result<()> {
    let copy = serde_json::from_slice(&fs::read(path)?)?;
    run_request(LocalRequest::Copy(copy), runtime_dir)
}

fn run_request(request: LocalRequest, runtime_dir: &Path) -> io::Result<()> {
    let response = send(&request, runtime_dir)?;
    println!("{}", serde_json::to_string_pretty(&response)?);
    result(response)?;
    Ok(())
}

pub(super) fn exchange(request: &LocalRequest, runtime_dir: &Path) -> io::Result<Value> {
    result(send(request, runtime_dir)?)
}

fn result(mut response: Value) -> io::Result<Value> {
    if response["ok"] != true {
        return Err(io::Error::other(
            response["error"]
                .as_str()
                .unwrap_or("Device command failed"),
        ));
    }
    Ok(response["result"].take())
}

fn send(request: &LocalRequest, runtime_dir: &Path) -> io::Result<Value> {
    let mut stream =
        UnixStream::connect(super::admin_socket_path::admin_socket_path(runtime_dir)?)?;
    if !matches!(request, LocalRequest::Copy(_)) {
        stream.set_read_timeout(Some(Duration::from_secs(40)))?;
    }
    transport::send(&mut stream, request)?;
    transport::receive(&mut stream)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_cli_sends_the_request_through_the_admin_socket() {
        let directory = std::env::temp_dir().join(uuid::Uuid::new_v4().simple().to_string());
        let root = directory.join("long-runtime-directory-".repeat(6));
        fs::create_dir_all(&root).unwrap();
        let source = root.join("source");
        let destination = root.join("destination");
        fs::write(&source, b"CLI test").unwrap();
        let request =
            serde_json::json!({"source":{"path":source},"destination":{"path":destination}});
        let path = root.join("copy.json");
        fs::write(&path, serde_json::to_vec(&request).unwrap()).unwrap();
        let service = crate::devices::device_with_kind("Mac", true);
        super::super::start_admin(service, &root).unwrap();

        run_copy_at(path.to_str().unwrap(), &root).unwrap();
        assert_eq!(fs::read(destination).unwrap(), b"CLI test");
        assert!(run_copy_at(path.to_str().unwrap(), &root).is_err());
        fs::remove_file(super::super::admin_socket_path::admin_socket_path(&root).unwrap())
            .unwrap();
        fs::remove_dir_all(directory).unwrap();
    }
}
