use super::*;

#[test]
fn requires_an_explicit_ssh_user_and_mac() {
    for target in ["user@dev-mini", "user_name@mini.example.ts.net"] {
        assert!(valid_target(target));
    }
    for target in [
        "",
        "@mini",
        "mini",
        "user@",
        "-V@mini",
        "user@-V",
        "a@b@c",
        "user@mini; id",
    ] {
        assert!(!valid_target(target), "{target}");
    }
}

#[test]
fn refuses_to_install_outside_a_received_package() {
    assert!(Stage::current().is_err());
}

#[test]
fn an_explicit_build_uses_its_own_lock() -> io::Result<()> {
    let directory = env::temp_dir().join(format!("agent-build-{}", Uuid::new_v4()));
    let development = directory.join("development");
    fs::create_dir_all(&development)?;
    let app = development.join("Agent.app");

    // The builder has removed the old app and has yet to publish its replacement.
    let builder = File::create_new(directory.join("build.lock"))?;
    builder.lock()?;
    let busy = package_existing(&app).unwrap_err();
    drop(builder);

    let missing = package_existing(&app).unwrap_err();
    fs::remove_dir_all(directory)?;
    assert_eq!(busy.kind(), io::ErrorKind::WouldBlock);
    assert_eq!(missing.kind(), io::ErrorKind::NotFound);
    Ok(())
}

#[test]
fn a_timeout_cannot_relax_the_permission_check() {
    assert!(requires_access(Err(io::ErrorKind::TimedOut.into())));

    let previous = Running {
        app: 12,
        helper: 13,
        has_access: true,
    };
    assert!(requires_access(Ok(previous)));
    let denied = Running {
        has_access: false,
        ..previous
    };
    assert!(!requires_access(Ok(denied)));
}

#[test]
fn workspace_service_must_run_from_a_separate_copy() {
    let app = Path::new("/Users/test/Applications/Agent.app");
    assert!(!separate_service(app, &app.join("Contents/MacOS/agent")).unwrap());
    assert!(separate_service(app, Path::new("/usr/bin/true")).unwrap());
}

#[test]
#[ignore = "only in a disposable macOS VM via tests/run.sh mac-update"]
fn install_and_restore() -> io::Result<()> {
    let input = Path::new("/Volumes/My Shared Files/input");
    let model = Command::new("/usr/sbin/sysctl")
        .args(["-n", "hw.model"])
        .output()?;
    assert!(model.stdout.starts_with(b"VirtualMac"));
    assert_eq!(env::current_exe()?, input.join("deploy-tests"));

    let home = env::home_dir().unwrap();
    let app = InstalledApp::new(&home);
    let installed = &app.bundle;
    assert!(!installed.try_exists()?);

    let previous = input.join("previous/Agent.app");
    let candidate = input.join("Agent.app");
    let tool = input.join("deploy");
    let initial = package(&previous, &tool)?;
    let update = package(&candidate, &tool)?;

    let plist = Path::new("Contents/Info.plist");
    let previous_info = fs::read(previous.join(plist))?;
    let candidate_info = fs::read(candidate.join(plist))?;
    assert_ne!(previous_info, candidate_info);

    // A development deployment must also refuse to replace a distribution install.
    let distribution = input.join("distribution/Agent.app");
    copy_app(&distribution, installed)?;
    assert_rejected(&update, "Expected a signed development build")?;
    assert_eq!(
        fs::read(installed.join(plist))?,
        fs::read(distribution.join(plist))?
    );
    fs::rename(installed, home.join("distribution.app"))?;

    copy_app(&previous, installed)?;
    let first = app.check(StartupCheck::Current)?;

    // A different signed version must fail the running-code check.
    let next_executable = candidate.join("Contents/MacOS/AgentApp");
    let mismatch = verify_running_code(first.app, &next_executable).unwrap_err();
    assert!(
        mismatch
            .to_string()
            .contains("not running the installed build"),
        "{mismatch}"
    );

    // Hold the helper's only request slot past the old six-second permission deadline.
    let busy = UnixStream::connect(&app.socket)?;
    let unblock = thread::spawn(move || {
        thread::sleep(Duration::from_secs(7));
        drop(busy);
    });
    let baseline = app.check(StartupCheck::Current);
    unblock.join().unwrap();
    assert_eq!(baseline?, first);

    let marker = app.socket.with_file_name("deploy-test.txt");
    fs::write(&marker, "saved data")?;

    // Close the connection before the expected archive arrives.
    let id = Uuid::new_v4();
    let truncated = Command::new("/bin/sh")
        .arg("-c")
        .arg(receive_command(id, &update))
        .stdin(Stdio::null())
        .status()?;
    assert!(!truncated.success());
    assert_clean(&home)?;

    // Reject every invalid candidate before the running app stops.
    let release = package(&distribution, &tool)?;
    assert_rejected(&release, "Expected a signed development build")?;

    let altered = home.join("altered/Agent.app");
    copy_app(&candidate, &altered)?;
    fs::write(altered.join(plist), &previous_info)?;
    let tampered = package(&altered, &tool)?;
    assert_rejected(&tampered, "Invalid signature for com.iamnoah.agent")?;

    // A valid local signature still lacks our Developer ID.
    let signed = Command::new("/usr/bin/codesign")
        .args(["--force", "--sign", "-"])
        .arg(&altered)
        .status()?;
    assert!(signed.success());
    let verified = Command::new("/usr/bin/codesign")
        .args(["--verify", "--deep", "--strict"])
        .arg(&altered)
        .status()?;
    assert!(verified.success());
    let wrong_signer = package(&altered, &tool)?;
    assert_rejected(&wrong_signer, "Invalid signature for com.iamnoah.agent")?;

    assert_clean(&home)?;
    assert_eq!(app.probe(None)?, first);
    assert_eq!(fs::read(installed.join(plist))?, previous_info);

    // The VM has never granted desktop access. Closing Agent must not change that baseline.
    assert!(!first.has_access);
    app.stop()?;
    deploy(&update)?;
    assert_eq!(fs::read(installed.join(plist))?, candidate_info);
    let mut current = app.probe(None)?;
    assert_ne!(current.app, first.app);

    use StartupFailure::*;
    for failure in [AppExits, AppSuspended, HelperStallsAndSenderDisconnects] {
        let (mut session, log) = start(&initial)?;
        let next = wait_for_restart(&app, current, &mut session)?;
        assert_eq!(fs::read(installed.join(plist))?, previous_info);

        match failure {
            AppExits => {
                // Answer the first few checks before quitting.
                thread::sleep(Duration::from_secs(3));
                assert_eq!(unsafe { libc::kill(next.app, libc::SIGTERM) }, 0);
            }
            AppSuspended => {
                // The helper can still answer while Agent itself is stopped.
                assert_eq!(unsafe { libc::kill(next.app, libc::SIGSTOP) }, 0);
            }
            HelperStallsAndSenderDisconnects => {
                assert_eq!(unsafe { libc::kill(next.helper, libc::SIGSTOP) }, 0);
                session.kill()?;
            }
        }
        assert!(!session.wait()?.success());

        let mut result = fs::read_to_string(&log)?;
        if matches!(failure, HelperStallsAndSenderDisconnects) {
            let deadline = Instant::now() + Duration::from_secs(70);
            while !result.contains("Restored the previous build") && Instant::now() < deadline {
                thread::sleep(Duration::from_millis(250));
                result = fs::read_to_string(&log)?;
            }
            println!("{result}");
        }
        assert!(result.contains("Restored the previous build"), "{result}");

        let restored = app.probe(None)?;
        assert_ne!(restored.app, next.app);
        assert_ne!(restored.app, current.app);
        assert_eq!(restored.has_access, first.has_access);
        assert_eq!(fs::read(installed.join(plist))?, candidate_info);
        current = restored;
    }

    // A real update must still work after recovery, and again after success.
    deploy(&initial)?;
    assert_eq!(fs::read(installed.join(plist))?, previous_info);
    deploy(&update)?;
    assert_eq!(fs::read(installed.join(plist))?, candidate_info);
    assert_eq!(app.probe(None)?.has_access, first.has_access);
    assert_eq!(fs::read_to_string(marker)?, "saved data");
    assert_clean(&home)?;
    Ok(())
}

enum StartupFailure {
    AppExits,
    AppSuspended,
    HelperStallsAndSenderDisconnects,
}

fn copy_app(source: &Path, destination: &Path) -> io::Result<()> {
    let status = Command::new("/usr/bin/ditto")
        .arg(source)
        .arg(destination)
        .status()?;
    assert!(status.success());
    Ok(())
}

fn assert_clean(home: &Path) -> io::Result<()> {
    for entry in fs::read_dir(home.join("Applications"))? {
        let name = entry?.file_name();
        let leftover = name.as_encoded_bytes().starts_with(b".agent-deploy-");
        assert!(!leftover, "Left a deployment folder behind: {name:?}");
    }
    Ok(())
}

fn assert_rejected(archive: &[u8], reason: &str) -> io::Result<()> {
    let (mut session, log) = start(archive)?;
    assert!(!session.wait()?.success());
    let result = fs::read_to_string(log)?;
    assert!(result.contains(reason), "{result}");
    Ok(())
}

fn deploy(archive: &[u8]) -> io::Result<()> {
    let (mut session, log) = start(archive)?;
    assert!(session.wait()?.success());
    let result = fs::read_to_string(log)?;
    assert!(result.ends_with("Installed\n"), "{result}");
    Ok(())
}

fn start(archive: &[u8]) -> io::Result<(Child, PathBuf)> {
    // Run the exact command and archive sent over SSH in a local shell in the guest.
    let mut shell = Command::new("/bin/sh");
    shell.arg("-c");
    let id = Uuid::new_v4();
    let log = env::home_dir()
        .unwrap()
        .join(format!("Library/Logs/Agent-deploy-{id}.log"));
    Ok((send(shell, id, archive)?, log))
}

fn wait_for_restart(
    app: &InstalledApp,
    previous: Running,
    session: &mut Child,
) -> io::Result<Running> {
    // Transfer and signature verification happen before the launch deadline starts.
    while session.try_wait()?.is_none() {
        if let Ok(next) = app.probe(Some(previous))
            && next.app != previous.app
        {
            return Ok(next);
        }
        thread::sleep(Duration::from_millis(50));
    }
    Err(io::Error::other("Did not see a new Agent process"))
}
