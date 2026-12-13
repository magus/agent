use super::super::join_workspace as service;
use super::Scenarios;
use std::io;

impl Scenarios<'_> {
    pub(in super::super) fn join_workspace(&self) -> io::Result<()> {
        service::start(self.home, self.endpoint)?;

        self.device.check("JoinWorkspaceTests/test_join_workspace")
    }
}
