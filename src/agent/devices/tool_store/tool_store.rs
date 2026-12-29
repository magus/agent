use super::desktop_action::send_action;
use super::desktop_helper::DesktopHelper;
use super::shell_command::run_shell;
use super::tool::Tool;
use crate::devices::computer_permissions;
#[cfg(not(target_os = "ios"))]
use crate::devices::tool_call::keep_deleting_old_results;
use crate::devices::tool_call::{CallStore, RunningCall, ToolReply};
use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Runs shell commands and desktop actions on this Mac.
pub(crate) struct ToolStore {
    device_id: String,
    desktop_helper: DesktopHelper,
    calls: Arc<CallStore>,
    pub(super) computer_permissions: Mutex<Option<(Instant, Result<(), String>)>>,
}

impl ToolStore {
    #[cfg(not(target_os = "ios"))]
    pub fn new(runtime_dir: PathBuf, device_id: String) -> Arc<Self> {
        // Agent.app holds the helper beside its own program.
        let executable = std::env::current_exe().expect("this program has a path");
        let helper = executable.with_file_name("desktop_service");
        Self::with_helper(runtime_dir, device_id, helper)
    }

    #[cfg(not(target_os = "ios"))]
    pub(super) fn with_helper(
        runtime_dir: PathBuf,
        device_id: String,
        helper: PathBuf,
    ) -> Arc<Self> {
        // A call and its screenshot are deleted together.
        let folder = runtime_dir.join("tool_calls");
        Arc::new(Self {
            device_id,
            calls: CallStore::new(folder.clone()),
            desktop_helper: DesktopHelper::new(helper, folder),
            computer_permissions: Mutex::default(),
        })
    }

    #[cfg(not(target_os = "ios"))]
    pub fn keep_deleting_old_results(&self) -> io::Result<()> {
        let folder = self.desktop_helper.output_dir.clone();
        keep_deleting_old_results(move || Ok(vec![folder.clone()]))
    }

    /// Ok when computer use can run; otherwise a reason that says how to fix it.
    pub fn computer_status(&self) -> Result<(), String> {
        let mut cached = self.computer_permissions.lock().unwrap();
        if let Some((checked, status)) = &*cached
            && checked.elapsed() < Duration::from_secs(2)
        {
            return status.clone();
        }

        let helper = &self.desktop_helper;
        let status = computer_permissions::check(&helper.executable, &helper.output_dir);
        *cached = Some((Instant::now(), status.clone()));
        status
    }

    pub fn start(self: &Arc<Self>, id: &str, tool: Tool) -> io::Result<()> {
        tool.validate()?;
        let request = serde_json::to_value(&tool)?;
        let store = self.clone();
        self.calls
            .start(id, request, move |call| store.run(&tool, call))
    }

    pub fn wait(&self, id: &str, wait: Duration) -> io::Result<Option<ToolReply>> {
        self.calls.wait(id, wait)
    }

    pub fn cancel(&self, id: &str) {
        self.calls.cancel(id);
    }

    /// The image behind a finished screenshot.
    #[cfg(not(target_os = "ios"))]
    pub fn screenshot(&self, reply: &ToolReply) -> io::Result<Option<Vec<u8>>> {
        let Some(path) = reply.output["capture"]["file"]["path"].as_str() else {
            return Ok(None);
        };
        std::fs::read(path).map(Some)
    }

    fn run(&self, tool: &Tool, call: &RunningCall) -> ToolReply {
        match tool {
            Tool::Shell {
                command,
                cwd,
                timeout_ms,
            } => run_shell(command, cwd, timeout_ms.map(Duration::from_millis), call),
            Tool::Computer { action } => {
                send_action(&self.desktop_helper, &self.device_id, action, call)
            }
        }
    }
}
