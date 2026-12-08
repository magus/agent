use super::simulator;
use std::{fs, io, path::Path};

#[test]
fn workspace_entry() -> io::Result<()> {
    super::check_entry_captures("iphone", capture)
}

fn capture(path: &Path) -> io::Result<()> {
    let simulator = simulator::Simulator::new();
    simulator.set_gallery_appearance();
    let home = super::mac::Home::new()?;
    let endpoint = simulator.home("com.iamnoah.agent").join("service.json");
    super::welcome_service::start(&home.0, &endpoint)?;

    simulator.verify_retired_link();
    assert!(simulator.check(&["Splash/test_splash"], &endpoint));

    let creations = super::create_attempts::start(&home.0, &endpoint)?;
    assert!(simulator.check(&["SaveKeyTests/test_save_key"], &endpoint));
    creations.check(simulator.clipboard()?);

    let documents = simulator
        .home("com.iamnoah.agent.layout-tests.xctrunner")
        .join("Documents/gallery");
    for (state, _, _) in super::WELCOME.iter().chain(super::SAVE_KEY) {
        let file = documents.join(format!("{state}.png"));
        fs::copy(file, path.join(state).join("iphone.png"))?;
        let bounds = documents.join(format!("{state}.key.json"));
        if bounds.exists() {
            fs::copy(bounds, path.join(state).join("iphone.key.json"))?;
        }
    }
    Ok(())
}
