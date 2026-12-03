use serde::Serialize;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;
use std::process::Command;
use std::sync::Mutex;

#[path = "flows.rs"]
mod flows;

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Status {
    Matched,
    Difference,
    MissingCapture,
}

pub(super) fn record(platform: &str, screen: &str, state: &str, status: Status) -> io::Result<()> {
    static CAPTURES: Mutex<BTreeMap<String, Capture>> = Mutex::new(BTreeMap::new());
    let output = Path::new("target/screen-gallery");
    fs::create_dir_all(output)?;
    let key = format!("{screen}/{state}");
    let id = format!("{platform}/{key}");
    let reference_path = format!("../../tests/ui/screen_gallery/references/{id}.png");
    let current = match status {
        Status::MissingCapture => None,
        _ => image(output, format!("{id}.png"))?,
    };
    let reference = image(output, reference_path)?;
    let diff_path = format!("{id}.diff.png");
    let diff = matches!(status, Status::Difference)
        .then_some(diff_path)
        .filter(|path| output.join(path).is_file() && reference.is_some());
    let mut summary = None;
    if diff.is_some() {
        let metadata = output.join(format!("{id}.diff.json"));
        if metadata.exists() {
            summary = Some(serde_json::from_slice(&fs::read(metadata)?)?);
        }
    }
    let mut captures = CAPTURES.lock().unwrap();
    if captures.is_empty() {
        prepare_viewer(output)?;
    }
    captures.insert(
        id,
        Capture {
            platform: platform.into(),
            key,
            status,
            reference,
            current,
            diff,
            summary,
        },
    );
    let report = serde_json::json!({"sections": flows::SECTIONS, "captures": *captures});
    let temporary = output.join("report.js.tmp");
    fs::write(&temporary, format!("window.gallery_report = {report};"))?;
    fs::rename(temporary, output.join("report.js"))
}

#[derive(Serialize)]
struct Capture {
    platform: String,
    key: String,
    status: Status,
    current: Option<Image>,
    reference: Option<Image>,
    diff: Option<String>,
    summary: Option<serde_json::Value>,
}

#[derive(Serialize)]
struct Image {
    path: String,
    width: u32,
    height: u32,
}

fn image(output: &Path, path: String) -> io::Result<Option<Image>> {
    let file = output.join(&path);
    if !file.exists() {
        return Ok(None);
    }
    let mut header = [0; 24];
    File::open(file)?.read_exact(&mut header)?;
    let width = u32::from_be_bytes(header[16..20].try_into().unwrap());
    let height = u32::from_be_bytes(header[20..24].try_into().unwrap());
    Ok(Some(Image {
        path,
        width,
        height,
    }))
}

fn prepare_viewer(output: &Path) -> io::Result<()> {
    let package = Path::new("tests/ui/screen_gallery/viewer");
    let lock = fs::read(package.join("package-lock.json"))?;
    let stamp = package.join("node_modules/.gallery-lock");
    if fs::read(&stamp).ok().as_ref() != Some(&lock) {
        npm(
            package,
            &["ci", "--prefer-offline", "--no-audit", "--no-fund"],
        )?;
        fs::write(stamp, lock)?;
    }
    npm(package, &["run", "build"])?;
    for name in ["viewer.js", "viewer.css"] {
        fs::copy(package.join("dist").join(name), output.join(name))?;
    }
    fs::copy(package.join("index.html"), output.join("index.html"))?;
    Ok(())
}

fn npm(package: &Path, args: &[&str]) -> io::Result<()> {
    let status = Command::new("npm")
        .args(args)
        .current_dir(package)
        .status()?;
    if !status.success() {
        return Err(io::Error::other(format!(
            "npm {} failed: {status}",
            args.join(" ")
        )));
    }
    Ok(())
}
