use super::member_service::{self, MemberAccess};
use super::simulator;
use std::{fs, io, path::Path};

#[test]
fn workspace_entry() -> io::Result<()> {
    super::check_entry_captures("iphone", capture)
}

fn capture(path: &Path) -> io::Result<()> {
    simulator::Simulator::build_ui_tests()?;
    std::thread::scope(|scope| {
        let join = scope.spawn(|| capture_join(path));
        let creation = capture_creation(path);
        creation.and(join.join().expect("Join workspace capture panicked"))
    })
}

fn capture_creation(path: &Path) -> io::Result<()> {
    let simulator = simulator::Simulator::new(path);
    simulator.set_gallery_appearance();
    let home = super::mac::Home::new()?;
    let endpoint = simulator.home("com.iamnoah.agent")?.join("service.json");
    super::welcome_service::start(&home.0, &endpoint)?;

    let retired_link = simulator.verify_retired_link();
    let welcome_passed = simulator.check("Splash/test_splash", &endpoint);
    let welcome_images = collect_images(&simulator, path, super::WELCOME);

    let creations = super::create_attempts::start(&home.0, &endpoint)?;
    let save_key_passed = simulator.check("SaveKeyTests/test_save_key", &endpoint);
    let save_key_images = collect_images(&simulator, path, super::SAVE_KEY);

    collect_images(&simulator, path, &super::WORKSPACE[..1])?;
    retired_link.and(welcome_images).and(save_key_images)?;
    if save_key_passed {
        creations.check(simulator.clipboard()?);
    }
    if !welcome_passed || !save_key_passed {
        return Err(io::Error::other("iPhone workspace creation checks failed"));
    }
    Ok(())
}

fn capture_join(path: &Path) -> io::Result<()> {
    let simulator = simulator::Simulator::new(path);
    simulator.set_gallery_appearance();
    let home = super::mac::Home::new()?;
    let endpoint = simulator.home("com.iamnoah.agent")?.join("service.json");
    super::join_service::start(&home.0, &endpoint)?;
    let join_passed = simulator.check("JoinWorkspaceTests/test_join_workspace", &endpoint);
    for column in super::JOIN_WORKSPACE {
        collect_images(&simulator, path, column)?;
    }

    for access in [MemberAccess::Tool, MemberAccess::NoRoles] {
        member_service::start(&home.0, &endpoint, access, "iPhone")?;

        let test = format!("WorkspaceTests/test_{}", access.gallery_state());
        if !simulator.check(&test, &endpoint) {
            return Err(io::Error::other("iPhone workspace role check failed"));
        }
    }
    collect_images(&simulator, path, &super::WORKSPACE[1..])?;
    if !join_passed {
        return Err(io::Error::other("iPhone gallery UI checks failed"));
    }
    Ok(())
}

fn collect_images(
    simulator: &simulator::Simulator,
    path: &Path,
    states: super::Column,
) -> io::Result<()> {
    let documents = simulator
        .home("com.iamnoah.agent.layout-tests.xctrunner")?
        .join("Documents/gallery");
    for (state, _, _) in states {
        let file = documents.join(format!("{state}.png"));
        match fs::copy(file, path.join(state).join("iphone.png")) {
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        }
        let bounds = documents.join(format!("{state}.key.json"));
        if bounds.exists() {
            fs::copy(bounds, path.join(state).join("iphone.key.json"))?;
        }
    }
    Ok(())
}
