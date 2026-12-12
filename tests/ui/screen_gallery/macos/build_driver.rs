use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

pub(super) fn build_driver(output: &Path) -> io::Result<PathBuf> {
    let source = Path::new("tests/ui/screen_gallery/macos");
    let case_list = swift_files(&source.join("cases"))?;
    let support_list = swift_files(&source.join("support"))?;

    // Each filename names a Swift function. The compiler checks its signature.
    let mut registry = String::from(
        "import Foundation\nlet gallery_cases: [String: @MainActor (URL) async throws -> Void] = [\n",
    );
    for case in &case_list {
        let name = case
            .file_stem()
            .and_then(|stem| stem.to_str())
            .ok_or_else(|| {
                io::Error::other(format!("Invalid case filename: {}", case.display()))
            })?;
        registry.push_str(&format!("    \"{name}\": {name},\n"));
    }
    registry.push_str("]\n");

    let registry_path = output.join("gallery_cases.swift");
    fs::write(&registry_path, registry)?;

    let driver = output.join("ui_driver");
    let status = Command::new("swiftc")
        .arg(source.join("UIDriver.swift"))
        .args(support_list)
        .args(case_list)
        .arg(registry_path)
        .arg("-o")
        .arg(&driver)
        .status()?;
    if !status.success() {
        return Err(io::Error::other(format!("Build Mac UI driver: {status}")));
    }

    Ok(driver)
}

fn swift_files(directory: &Path) -> io::Result<Vec<PathBuf>> {
    let mut file_list = Vec::new();
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        if path
            .extension()
            .is_some_and(|extension| extension == "swift")
        {
            file_list.push(path);
        }
    }

    file_list.sort();
    Ok(file_list)
}
