use super::super::Context;
use crate::service::screen_gallery::workspace;
use crate::service::screen_gallery::workspace::service::MemberAccess;
use std::io;

impl Context<'_> {
    pub(in super::super) fn workspace(&self) -> io::Result<()> {
        for access in [MemberAccess::Tool, MemberAccess::NoRoles] {
            workspace::service::start(self.home, self.endpoint, access, self.device.name())?;

            let test = format!("WorkspaceTests/test_{}", access.gallery_state());
            self.device.check(&test)?;
        }

        Ok(())
    }
}
