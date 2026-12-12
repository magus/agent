use super::member_service::{self, MemberAccess};
use super::simulator;
use super::test_home::TestHome;
use std::{io, path::Path, process::Command};

#[test]
fn workspace_entry() -> io::Result<()> {
    super::check_entry_captures("iphone", capture)
}

fn capture(path: &Path) -> io::Result<()> {
    simulator::Simulator::build_ui_tests()?;
    std::thread::scope(|scope| {
        let join = scope.spawn(|| run_on_simulator(path, capture_join));
        let creation = run_on_simulator(path, capture_creation);
        creation.and(join.join().expect("Join workspace capture panicked"))
    })
}

fn capture_creation(simulator: &simulator::Simulator) -> io::Result<()> {
    let home = TestHome::new()?;
    let endpoint = simulator.home("com.iamnoah.agent")?.join("service.json");
    super::welcome_service::start(&home.0, &endpoint)?;

    let retired_link = simulator.verify_retired_link();
    let welcome_passed = simulator.check("Splash/test_splash", &endpoint);

    let creations = super::create_attempts::start(&home.0, &endpoint)?;
    let save_key_passed = simulator.check("SaveKeyTests/test_save_key", &endpoint);

    retired_link?;
    if save_key_passed {
        creations.check(simulator.clipboard()?);
    }
    if !welcome_passed || !save_key_passed {
        return Err(io::Error::other("iPhone workspace creation checks failed"));
    }
    Ok(())
}

fn capture_join(simulator: &simulator::Simulator) -> io::Result<()> {
    let home = TestHome::new()?;
    let endpoint = simulator.home("com.iamnoah.agent")?.join("service.json");
    super::join_service::start(&home.0, &endpoint)?;
    let join_passed = simulator.check("JoinWorkspaceTests/test_join_workspace", &endpoint);

    for access in [MemberAccess::Tool, MemberAccess::NoRoles] {
        member_service::start(&home.0, &endpoint, access, "iPhone")?;

        let test = format!("WorkspaceTests/test_{}", access.gallery_state());
        if !simulator.check(&test, &endpoint) {
            return Err(io::Error::other("iPhone workspace role check failed"));
        }
    }
    if !join_passed {
        return Err(io::Error::other("iPhone gallery UI checks failed"));
    }
    Ok(())
}

fn run_on_simulator(
    path: &Path,
    run: fn(&simulator::Simulator) -> io::Result<()>,
) -> io::Result<()> {
    let simulator = simulator::Simulator::new(path);
    simulator.set_gallery_appearance();

    let result = run(&simulator);
    let container = simulator.home("com.iamnoah.agent.layout-tests.xctrunner")?;
    let captures = container.join("Documents/gallery");
    if captures.is_dir() {
        let status = Command::new("/usr/bin/ditto")
            .arg(captures)
            .arg(path)
            .status()?;
        if !status.success() {
            return Err(io::Error::other("Could not copy iPhone gallery captures"));
        }
    }

    result
}
