use super::super::Context;
use crate::service::screen_gallery::join_workspace as service;
use std::io;

impl Context<'_> {
    pub(in super::super) fn join_workspace(&self) -> io::Result<()> {
        service::start(self.home, self.endpoint)?;

        self.device.check("JoinWorkspaceTests/test_join_workspace")
    }
}
