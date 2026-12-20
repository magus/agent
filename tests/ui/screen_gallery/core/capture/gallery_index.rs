use serde::Serialize;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use super::sections::{IPHONE_ONLY, MAC_ONLY, SECTIONS};

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Status {
    Matched,
    Difference,
    MissingCapture,
}

pub(super) fn output_dir() -> PathBuf {
    std::env::var_os("AGENT_GALLERY_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target/screen-gallery"))
}

pub(super) fn record(
    platform: &str,
    screen: &str,
    state: &str,
    status: Status,
    variant: Option<&str>,
) -> io::Result<()> {
    static CAPTURES: Mutex<BTreeMap<String, Capture>> = Mutex::new(BTreeMap::new());
    let output = output_dir();
    fs::create_dir_all(&output)?;
    let key = format!("{screen}/{state}");
    let id = format!("{platform}/{key}");
    let reference_id = variant.map_or_else(
        || platform.to_owned(),
        |variant| format!("{platform}.{variant}"),
    );
    let reference_file = Path::new("tests/ui/screen_gallery/screens")
        .join(&key)
        .join(format!("{reference_id}.png"));
    let reference_path = format!("{key}/{reference_id}.reference.png");
    let current = match status {
        Status::MissingCapture => None,
        _ => image(&output, format!("{key}/{platform}.png"))?,
    };
    let reference = if reference_file.is_file() {
        fs::create_dir_all(output.join(&key))?;
        fs::copy(reference_file, output.join(&reference_path))?;
        image(&output, reference_path)?
    } else {
        None
    };
    let diff_path = format!("{key}/{platform}.diff.png");
    let diff = matches!(status, Status::Difference)
        .then_some(diff_path)
        .filter(|path| output.join(path).is_file() && reference.is_some());
    let mut summary = None;
    if diff.is_some() {
        let metadata = output.join(format!("{key}/{platform}.diff.json"));
        if metadata.exists() {
            summary = Some(serde_json::from_slice(&fs::read(metadata)?)?);
        }
    }
    let mut captures = CAPTURES.lock().unwrap();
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
    let report = serde_json::json!({
        "sections": SECTIONS,
        "mac_only": MAC_ONLY,
        "iphone_only": IPHONE_ONLY,
        "captures": *captures,
        "source_fingerprint": std::env::var("AGENT_GALLERY_SOURCE_FINGERPRINT").ok(),
    });
    let temporary = output.join("report.json.tmp");
    fs::write(&temporary, serde_json::to_vec(&report)?)?;
    fs::rename(temporary, output.join("report.json"))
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
