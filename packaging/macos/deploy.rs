use sha2::{Digest, Sha256};
use std::env;
use std::ffi::CString;
use std::fs::{self, File};
use std::io::{self, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitCode, Stdio};
use std::thread;
use std::time::{Duration, Instant};
use uuid::Uuid;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> io::Result<()> {
    const USAGE: &str = "Usage: cargo run -p deploy -- USER@MAC [PATH/Agent.app]";
    let argument_list: Vec<_> = env::args().skip(1).collect();
    let (target, archive) = match argument_list.as_slice() {
        [flag] if flag == "--help" => {
            println!("{USAGE}");
            return Ok(());
        }
        [flag] if flag == "--install" => return supervise(),
        [flag] if flag == "--apply" => return install(),
        [target] if valid_target(target) => (target, build_package()?),
        [target, path] if valid_target(target) => (target, package_existing(Path::new(path))?),
        _ => return Err(io::Error::other(USAGE)),
    };

    println!("Sending Agent.app to {target}");
    let id = Uuid::new_v4();
    println!("Result on {target}: ~/Library/Logs/Agent-deploy-{id}.log");
    let mut ssh = Command::new("tailscale");
    ssh.args(["ssh", target]);
    let mut session = send(ssh, id, &archive)?;
    if !session.wait()?.success() {
        return Err(io::Error::other(
            "Deployment did not confirm success. Check the remote log if installation started.",
        ));
    }
    Ok(())
}

fn build_package() -> io::Result<Vec<u8>> {
    // The builder copies the signed bundle before another build can replace it.
    let root = Path::new(".build");
    fs::create_dir_all(root)?;
    let directory = root.join(format!("deploy-{}", Uuid::new_v4()));
    fs::create_dir(&directory)?;
    let snapshot = directory.join("Agent.app");
    let result = build_app(&snapshot).and_then(|()| package_existing(&snapshot));
    fs::remove_dir_all(directory)?;
    result
}

fn package_existing(app: &Path) -> io::Result<Vec<u8>> {
    // The development and distribution folders share the platform's build lock.
    // Resolve it from the supplied path, which may belong to a different checkout.
    let output_dir = app.parent().unwrap_or(Path::new("."));
    let lock_path = output_dir.join("../build.lock");
    let lock;
    if lock_path.try_exists()? {
        lock = File::open(lock_path)?;
        lock.try_lock_shared().map_err(|error| match error {
            fs::TryLockError::Error(error) => error,
            fs::TryLockError::WouldBlock => io::Error::new(
                io::ErrorKind::WouldBlock,
                "Agent.app is being built. Retry when the build finishes.",
            ),
        })?;
    }

    verify_build(app)?;
    let tool = env::current_exe()?;
    package(app, &tool)
}

fn build_app(snapshot: &Path) -> io::Result<()> {
    let mut build = Command::new("packaging/macos/app.sh");
    build.arg("--copy-to").arg(snapshot);

    // Cargo exports the deploy package's metadata. Passing it into the app build
    // changes ring's build inputs and invalidates the signed development build.
    for (key, _) in env::vars_os() {
        let name = key.as_encoded_bytes();
        if name.starts_with(b"CARGO_PKG_") || name.starts_with(b"CARGO_MANIFEST_") {
            build.env_remove(key);
        }
    }
    if !build.status()?.success() {
        return Err(io::Error::other("Could not build Agent.app"));
    }
    Ok(())
}

fn valid_target(target: &str) -> bool {
    let Some((user, host)) = target.split_once('@') else {
        return false;
    };
    [user, host].iter().all(|part| {
        part.starts_with(|c: char| c.is_ascii_alphanumeric())
            && part
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
    })
}

fn package(app: &Path, tool: &Path) -> io::Result<Vec<u8>> {
    let app = app.canonicalize()?;
    let tar = Command::new("/usr/bin/tar")
        .args(["-czf", "-", "-C"])
        .arg(tool.parent().unwrap())
        .arg("deploy")
        .arg("-C")
        .arg(app.parent().unwrap())
        .arg("Agent.app")
        .output()?;
    if !tar.status.success() {
        return Err(io::Error::other(
            String::from_utf8_lossy(&tar.stderr).into_owned(),
        ));
    }
    Ok(tar.stdout)
}

fn receive_command(id: Uuid, archive: &[u8]) -> String {
    // Only the generated ID and hex digest enter the shell. Successful exec clears the trap.
    let digest = Sha256::digest(archive);
    let stage = format!(".agent-deploy-{id}");
    format!(
        "cd ~/Applications && mkdir -m 700 {stage} && cd {stage} \
         && trap 'rm -f build.tgz && rmdir ../{stage}' EXIT \
         && cat > build.tgz && echo '{digest:x}  build.tgz' | /usr/bin/shasum -a 256 -c - \
         && /usr/bin/tar -xzf build.tgz && exec ./deploy --install"
    )
}

fn send(mut ssh: Command, id: Uuid, archive: &[u8]) -> io::Result<Child> {
    let command = receive_command(id, archive);
    let mut child = ssh.arg(command).stdin(Stdio::piped()).spawn()?;
    if let Err(error) = child.stdin.take().unwrap().write_all(archive) {
        let _ = child.wait();
        return Err(error);
    }
    Ok(child)
}

// The SSH process only waits. A separate session owns the swap, restart and rollback.
fn supervise() -> io::Result<()> {
    let stage = Stage::current()?;
    let log = stage
        .home
        .join(format!("Library/Logs/Agent-deploy-{}.log", stage.id));
    let output = File::create_new(&log)?;
    let mut worker = Command::new(env::current_exe()?);
    worker
        .arg("--apply")
        .stdin(Stdio::null())
        .stdout(output.try_clone()?)
        .stderr(output);

    // setsid is async-signal-safe between fork and exec.
    unsafe {
        worker.pre_exec(|| {
            if libc::setsid() == -1 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }

    let status = worker.status()?;
    io::copy(&mut File::open(log)?, &mut io::stdout())?;
    if !status.success() {
        return Err(io::Error::other("Installation failed"));
    }
    Ok(())
}

fn install() -> io::Result<()> {
    let stage = Stage::current()?;
    let app = InstalledApp::new(&stage.home);
    let candidate = stage.directory.join("Agent.app");

    // Consume this once. Never reuse a folder left by an interrupted swap.
    fs::remove_file(stage.directory.join("build.tgz"))?;
    let _exclusive = stage
        .check(&app.bundle, &candidate)
        .inspect_err(|_| stage.clean())?;

    let _ = writeln!(io::stdout(), "Installing {}", app.bundle.display());
    app.stop()?;
    if let Err(error) = exchange(&candidate, &app.bundle) {
        app.launch()?;
        stage.clean();
        return Err(error);
    }

    if let Err(error) = app.launch() {
        let _ = writeln!(
            io::stdout(),
            "New build failed ({error}). Restoring {}",
            candidate.display()
        );
        app.stop()?;
        exchange(&candidate, &app.bundle)?;
        app.launch()?;

        // Leave both copies available if any recovery step above failed.
        stage.clean();
        return Err(io::Error::other("Restored the previous build"));
    }

    stage.clean();
    println!("Installed");
    Ok(())
}

struct Stage {
    home: PathBuf,
    directory: PathBuf,
    id: Uuid,
}

impl Stage {
    fn check(&self, installed: &Path, candidate: &Path) -> io::Result<File> {
        // Only other installers take this lock. Agent keeps serving tools until restart.
        let directory = File::open(self.home.join("Applications"))?;
        directory.try_lock()?;
        verify_build(installed)?;
        verify_build(candidate)?;
        check_service(installed, &self.home)?;
        Ok(directory)
    }

    fn clean(&self) {
        if let Err(error) = fs::remove_dir_all(&self.directory) {
            eprintln!("Could not remove {} ({error})", self.directory.display());
        }
    }

    fn current() -> io::Result<Self> {
        let home = env::home_dir().ok_or_else(|| io::Error::other("No home directory"))?;
        let directory = env::current_dir()?;
        let id = directory
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(|name| name.strip_prefix(".agent-deploy-"))
            .and_then(|id| Uuid::parse_str(id).ok())
            .ok_or_else(|| io::Error::other("Expected a deployment folder"))?;
        let expected_location = directory.parent() == Some(&home.join("Applications"))
            && env::current_exe()? == directory.join("deploy");
        let owner = fs::metadata(&directory)?.uid();
        let logged_in_owner = owner != 0
            && owner == unsafe { libc::getuid() }
            && owner == fs::metadata("/dev/console")?.uid();
        if !expected_location || !logged_in_owner {
            return Err(io::Error::other(
                "Run the deployment as the logged-in Mac user",
            ));
        }
        Ok(Self {
            home,
            directory,
            id,
        })
    }
}

fn verify_build(app: &Path) -> io::Result<()> {
    let contents = app.join("Contents");
    let binaries = contents.join("MacOS");
    let invalid = || {
        io::Error::other(format!(
            "Expected a signed development build at {}",
            app.display()
        ))
    };
    if app.file_name().is_none_or(|name| name != "Agent.app") {
        return Err(invalid());
    }
    for path in [app, &contents, &binaries] {
        if !path.symlink_metadata()?.is_dir() {
            return Err(invalid());
        }
    }
    for name in ["AgentApp", "desktop_service", "agent"] {
        let attributes = binaries.join(name).symlink_metadata()?;
        if !attributes.is_file() || attributes.mode() & 0o111 == 0 {
            return Err(invalid());
        }
    }

    let app_id = "com.iamnoah.agent";
    verify_signature(app, app_id)?;
    verify_signature(
        &binaries.join("desktop_service"),
        "com.iamnoah.agent.desktop_service",
    )?;
    verify_signature(&binaries.join("agent"), app_id)?;

    let plist = contents.join("Info.plist");
    for (key, expected) in [
        ("CFBundleExecutable", "AgentApp"),
        ("CFBundleIdentifier", app_id),
        ("AgentBuild", "development"),
    ] {
        let matches = plist_field(&plist, key).is_ok_and(|value| value == expected.as_bytes());
        if !matches {
            return Err(invalid());
        }
    }
    Ok(())
}

fn verify_signature(path: &Path, identifier: &str) -> io::Result<()> {
    // Require our Developer ID Application certificate, including for both nested tools.
    let requirement = format!(
        r#"-R=identifier "{identifier}" and anchor apple generic and certificate 1[field.1.2.840.113635.100.6.2.6] exists and certificate leaf[field.1.2.840.113635.100.6.1.13] exists and certificate leaf[subject.OU] = "78Z6KJV687""#
    );
    let status = Command::new("/usr/bin/codesign")
        .args(["--verify", "--deep", "--strict"])
        .arg(requirement)
        .arg(path)
        .status()?;
    if !status.success() {
        return Err(io::Error::other(format!(
            "Invalid signature for {identifier}"
        )));
    }
    Ok(())
}

fn plist_field(plist: &Path, key: &str) -> io::Result<Vec<u8>> {
    let field = Command::new("/usr/bin/plutil")
        .args(["-extract", key, "raw", "-n"])
        .arg(plist)
        .output()?;
    if !field.status.success() {
        return Err(io::Error::other(format!(
            "Cannot read {key} in {}",
            plist.display()
        )));
    }
    Ok(field.stdout)
}

fn check_service(app: &Path, home: &Path) -> io::Result<()> {
    let plist = home.join("Library/LaunchAgents/com.iamnoah.agent.service.plist");
    if !plist.try_exists()? {
        return Ok(());
    }
    let path = plist_field(&plist, "ProgramArguments.0")?;
    let executable = Path::new(std::ffi::OsStr::from_bytes(&path));
    if !separate_service(app, executable)? {
        return Err(io::Error::other(
            "Move the workspace service outside Agent.app first",
        ));
    }
    Ok(())
}

fn separate_service(app: &Path, executable: &Path) -> io::Result<bool> {
    Ok(!executable.starts_with(app) && !executable.canonicalize()?.starts_with(app))
}

fn exchange(first: &Path, second: &Path) -> io::Result<()> {
    let first = CString::new(first.as_os_str().as_bytes())?;
    let second = CString::new(second.as_os_str().as_bytes())?;
    // Both paths are NUL-terminated and live through the atomic exchange.
    if unsafe { libc::renamex_np(first.as_ptr(), second.as_ptr(), libc::RENAME_SWAP) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

struct InstalledApp {
    bundle: PathBuf,
}

impl InstalledApp {
    fn new(home: &Path) -> Self {
        Self {
            bundle: home.join("Applications/Agent.app"),
        }
    }

    /// Opens Agent and waits until it has run for ten seconds.
    fn launch(&self) -> io::Result<i32> {
        let deadline = Instant::now() + Duration::from_secs(30);
        self.open(deadline)?;

        let mut previous = None;
        let mut since = Instant::now();
        let mut last_error = io::Error::other("Agent did not stay open");
        while Instant::now() < deadline {
            let delay = match self.probe(previous) {
                Ok(pid) => {
                    if previous != Some(pid) {
                        since = Instant::now();
                        previous = Some(pid);
                    }
                    if since.elapsed() >= Duration::from_secs(10) {
                        let _ = writeln!(io::stdout(), "Verified app PID {pid} and its helper");
                        return Ok(pid);
                    }
                    Duration::from_secs(1)
                }
                Err(error) => {
                    previous = None;
                    last_error = error;
                    Duration::from_millis(250)
                }
            };
            let remaining = deadline.saturating_duration_since(Instant::now());
            thread::sleep(remaining.min(delay));
        }
        if previous.is_some() {
            let seconds = since.elapsed().as_secs();
            return Err(io::Error::other(format!(
                "Agent stayed open for only {seconds}s"
            )));
        }
        Err(io::Error::other(format!(
            "Startup check timed out ({last_error})"
        )))
    }

    fn open(&self, deadline: Instant) -> io::Result<()> {
        let mut opener = Command::new("/usr/bin/open")
            .args(["-g", "-n"])
            .arg(&self.bundle)
            .spawn()?;
        while Instant::now() < deadline {
            if let Some(status) = opener.try_wait()? {
                if !status.success() {
                    return Err(io::Error::other("Could not open Agent.app"));
                }
                return Ok(());
            }
            thread::sleep(Duration::from_millis(50));
        }

        let _ = opener.kill();
        let _ = opener.wait();
        Err(io::Error::other("Timed out opening Agent.app"))
    }

    /// Finds the running app. Checks its code and its helper once for each new process.
    fn probe(&self, previous: Option<i32>) -> io::Result<i32> {
        let executable = self.bundle.join("Contents/MacOS/AgentApp");
        let (pid, _) = self
            .process_list()?
            .into_iter()
            .find(|(_, path)| *path == executable)
            .ok_or_else(|| io::Error::other("Agent is not running"))?;
        require_unsuspended(pid)?;
        if previous != Some(pid) {
            verify_running_code(pid, &executable)?;
            self.check_helper()?;
        }
        Ok(pid)
    }

    /// Agent starts its helper for the first screen action. Check that it can start at all.
    /// Only a helper started by Agent can see this Mac's desktop permissions.
    fn check_helper(&self) -> io::Result<()> {
        let mut helper = Command::new(self.bundle.join("Contents/MacOS/desktop_service"))
            .arg(env::temp_dir())
            .arg("--permissions")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .spawn()?;
        let deadline = Instant::now() + Duration::from_secs(5);
        while helper.try_wait()?.is_none() {
            if Instant::now() >= deadline {
                let _ = helper.kill();
                let _ = helper.wait();
                return Err(io::Error::other("The desktop helper did not answer"));
            }
            thread::sleep(Duration::from_millis(50));
        }
        let output = helper.wait_with_output()?;
        let answer: serde_json::Value = serde_json::from_slice(&output.stdout)?;
        if !output.status.success() || !answer["accessibility"].is_boolean() {
            return Err(io::Error::other("Unexpected desktop helper answer"));
        }
        Ok(())
    }

    fn stop(&self) -> io::Result<()> {
        for (pid, path) in self.process_list()? {
            terminate(pid, &path)?;
        }
        Ok(())
    }

    fn process_list(&self) -> io::Result<Vec<(i32, PathBuf)>> {
        let mut process_list = Vec::new();
        let uid = unsafe { libc::getuid() };
        let list = Command::new("/bin/ps")
            .args(["-U", &uid.to_string(), "-o", "pid="])
            .output()?;
        if !list.status.success() {
            return Err(io::Error::other("Could not list running apps"));
        }
        let rows = String::from_utf8_lossy(&list.stdout);
        for name in ["AgentApp", "desktop_service"] {
            let executable = self.bundle.join("Contents/MacOS").join(name);
            for pid in rows
                .split_whitespace()
                .filter_map(|value| value.parse().ok())
            {
                if uses_path(pid, &executable) {
                    process_list.push((pid, executable.clone()));
                }
            }
        }
        Ok(process_list)
    }
}

fn require_unsuspended(pid: i32) -> io::Result<()> {
    let mut info = std::mem::MaybeUninit::<libc::proc_bsdinfo>::uninit();
    let size = size_of::<libc::proc_bsdinfo>() as i32;
    let count = unsafe {
        libc::proc_pidinfo(
            pid,
            libc::PROC_PIDTBSDINFO,
            0,
            info.as_mut_ptr().cast(),
            size,
        )
    };
    if count != size {
        return Err(io::Error::last_os_error());
    }
    // proc_pidinfo wrote the full structure.
    let info = unsafe { info.assume_init() };
    if matches!(info.pbi_status, libc::SSTOP | libc::SZOMB) {
        return Err(io::Error::other(format!("PID {pid} is stopped")));
    }
    Ok(())
}

fn terminate(pid: i32, executable: &Path) -> io::Result<()> {
    for signal in [libc::SIGTERM, libc::SIGKILL] {
        if !uses_path(pid, executable) {
            return Ok(());
        }
        // Only target the one process whose executable path we just checked.
        if unsafe { libc::kill(pid, signal) } != 0 && uses_path(pid, executable) {
            return Err(io::Error::last_os_error());
        }
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline {
            if !uses_path(pid, executable) {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    Err(io::Error::other("Agent did not stop"))
}

fn verify_running_code(pid: i32, executable: &Path) -> io::Result<()> {
    // The path can still name an older process after a bundle replacement.
    let details = Command::new("/usr/bin/codesign")
        .args(["-d", "--verbose=3"])
        .arg(executable)
        .output()?;
    let text = String::from_utf8_lossy(&details.stderr);
    let hash = text
        .lines()
        .find_map(|line| line.strip_prefix("CDHash="))
        .filter(|value| value.len() == 40 && value.bytes().all(|c| c.is_ascii_hexdigit()))
        .ok_or_else(|| io::Error::other("Missing signed executable hash"))?;
    let verified = Command::new("/usr/bin/codesign")
        .arg("--verify")
        .arg(format!(r#"-R=cdhash H"{hash}""#))
        .arg(pid.to_string())
        .output()?;
    if !verified.status.success() {
        return Err(io::Error::other(format!(
            "PID {pid} is not running the installed build"
        )));
    }
    Ok(())
}

fn uses_path(pid: i32, executable: &Path) -> bool {
    if pid <= 1 {
        return false;
    }
    let mut path = [0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    // proc_pidpath writes at most the supplied buffer length.
    let count = unsafe { libc::proc_pidpath(pid, path.as_mut_ptr().cast(), path.len() as u32) };
    count > 0 && path[..count as usize] == *executable.as_os_str().as_bytes()
}

#[cfg(test)]
mod deploy_test;
