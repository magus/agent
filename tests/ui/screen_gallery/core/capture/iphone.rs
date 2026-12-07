use super::simulator;
use std::{fs, io, path::Path};

#[test]
fn splash() -> io::Result<()> {
    super::check_splash_capture("iphone", capture)
}

fn capture(path: &Path) -> io::Result<()> {
    let simulator = simulator::Simulator::new("Splash");
    simulator.set_gallery_appearance();
    let home = super::mac::Home::new()?;
    let endpoint = simulator.home("com.iamnoah.agent").join("service.json");
    super::welcome_service::start(&home.0, &endpoint)?;

    simulator.verify_retired_link();
    assert!(simulator.check(&["Splash/test_splash"], &endpoint));

    let documents = simulator
        .home("com.iamnoah.agent.layout-tests.xctrunner")
        .join("Documents/gallery");
    for state in ["initial", "startup_error"] {
        let source = documents.join("agent/splash").join(format!("{state}.png"));
        fs::copy(source, path.join(state).join("iphone.png"))?;
    }
    Ok(())
}
