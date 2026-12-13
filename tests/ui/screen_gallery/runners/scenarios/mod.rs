mod join_workspace;
mod secret_key;
mod welcome;
mod workspace;

use std::{io, path::Path, process::Output};

pub(super) trait Device {
    fn check(&self, test: &str) -> io::Result<()>;
    fn verify_retired_link(&self) -> io::Result<()>;
    fn clipboard(&self) -> io::Result<Output>;
    fn name(&self) -> &'static str;
}

pub(super) struct Scenarios<'a> {
    pub home: &'a Path,
    pub endpoint: &'a Path,
    pub device: &'a dyn Device,
}

impl Scenarios<'_> {
    pub(super) fn creation(&self) -> io::Result<()> {
        let welcome = self.welcome();
        welcome.and(self.secret_key())
    }

    pub(super) fn join(&self) -> io::Result<()> {
        let joined = self.join_workspace();
        joined.and(self.workspace())
    }
}
