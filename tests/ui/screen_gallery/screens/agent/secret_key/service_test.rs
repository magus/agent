use super::Creations;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::os::unix::process::ExitStatusExt;
use std::process::{ExitStatus, Output};

#[test]
fn only_a_matching_retry_and_the_copied_key_can_pass() {
    let key = "JoinGalleryFixtureOnly";
    let verifier = format!("{:x}", Sha256::digest(key.as_bytes()));
    let request = json!({"recovery_verifier": verifier, "name": "Studio"});

    let creations = Creations::default();
    let check = |text: &str| {
        creations.check(Output {
            status: ExitStatus::from_raw(0),
            stdout: text.as_bytes().to_vec(),
            stderr: Vec::new(),
        })
    };

    creations.attempts.lock().unwrap().push(request.clone());
    assert!(check(key).is_err());

    creations.attempts.lock().unwrap().push(request.clone());
    check(key).unwrap();

    assert!(check("short").is_err());
    assert!(check("JoinGalleryFixtureElse").is_err());

    creations.attempts.lock().unwrap()[1]["name"] = json!("Another studio");
    assert!(check(key).is_err());

    *creations.attempts.lock().unwrap() = vec![request; 3];
    assert!(check(key).is_err());
}
