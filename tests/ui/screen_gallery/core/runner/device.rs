use std::{io, path::PathBuf, process::Output};

pub(super) type RunnerHome = Box<dyn Fn() -> io::Result<PathBuf> + Send + Sync>;

pub(super) trait Device {
    fn check(&self, test: &str) -> io::Result<()>;
    fn set_reduce_motion(&self, enabled: bool) -> io::Result<()>;
    fn runner_home(&self) -> RunnerHome;
    fn verify_retired_link(&self) -> io::Result<()>;
    fn clipboard(&self) -> io::Result<Output>;
    fn name(&self) -> &'static str;
}
