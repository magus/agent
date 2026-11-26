use super::manifest::Manifest;
use super::stream::{receive_files, send_files};
use crate::devices::transport;
use serde_json::Value;
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::thread;

#[test]
fn directory_round_trip_preserves_links_and_executables() {
    let directory = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    let source = directory.join("source");
    let destination = directory.join("destination");
    fs::create_dir_all(source.join("bin")).unwrap();
    let executable = source.join("bin/run");
    fs::write(&executable, b"#!/bin/sh\nexit 0\n").unwrap();
    fs::set_permissions(&executable, fs::Permissions::from_mode(0o751)).unwrap();
    symlink("bin/run", source.join("run")).unwrap();
    fs::create_dir(&destination).unwrap();
    fs::write(destination.join("old"), "old").unwrap();

    let manifest = Manifest::scan(&source).unwrap();
    let (mut sender, mut receiver) = UnixStream::pair().unwrap();
    let receipt = thread::scope(|scope| {
        scope.spawn(|| {
            let ready: Value = transport::receive(&mut sender).unwrap();
            assert_eq!(ready["ok"], true);
            send_files(&mut sender, &source, &manifest, &|| Ok(())).unwrap();
        });
        receive_files(
            &mut receiver,
            &destination,
            &directory,
            0,
            &manifest,
            &|| Ok(()),
            |stage| stage.publish(&destination, true),
        )
        .unwrap()
    });

    assert_eq!(receipt.file_count, 1);
    assert_eq!(receipt.size, fs::metadata(executable).unwrap().len());
    assert_eq!(receipt.sha256.len(), 64);
    assert_eq!(
        fs::metadata(destination.join("run"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o751
    );
    assert_eq!(
        fs::read_link(destination.join("run")).unwrap(),
        Path::new("bin/run")
    );
    assert!(!destination.join("old").exists());
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn hash_mismatch_preserves_destination_and_cleans_staging() {
    use std::io::Write;

    let directory = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    fs::create_dir(&directory).unwrap();
    let destination = directory.join("keep");
    fs::write(&destination, "old").unwrap();
    let manifest = Manifest::scan(&destination).unwrap();
    let (mut sender, mut receiver) = UnixStream::pair().unwrap();
    sender.write_all(b"new").unwrap();
    transport::send(&mut sender, &"wrong").unwrap();

    let result = receive_files(
        &mut receiver,
        &destination,
        &directory,
        0,
        &manifest,
        &|| Ok(()),
        |stage| stage.publish(&destination, true),
    );
    assert!(result.err().unwrap().to_string().contains("SHA-256"));
    assert_eq!(fs::read_to_string(&destination).unwrap(), "old");
    assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);

    let result = receive_files(
        &mut receiver,
        &destination,
        &directory,
        u64::MAX,
        &manifest,
        &|| Ok(()),
        |_| unreachable!(),
    );
    assert!(result.err().unwrap().to_string().contains("free space"));
    fs::remove_dir_all(directory).unwrap();
}
