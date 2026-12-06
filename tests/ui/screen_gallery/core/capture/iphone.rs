use super::simulator;
use std::{fs, io, path::Path};

#[test]
fn splash() -> io::Result<()> {
    super::check_splash_capture("iphone", capture)
}

fn capture(path: &Path) -> io::Result<()> {
    let simulator = simulator::Simulator::new("Splash");
    simulator.set_gallery_appearance();
    simulator.launch();
    simulator.verify_retired_link();
    assert!(simulator.check(&["Splash/test_splash"]));

    let documents = simulator
        .home("com.iamnoah.agent.layout-tests.xctrunner")
        .join("Documents/gallery");
    fs::copy(documents.join("agent/splash/initial.png"), path)?;
    Ok(())
}
