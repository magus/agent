use super::super::Context;
use crate::service::screen_gallery::workspace::{self as service, MemberAccess};
use std::io;

impl Context<'_> {
    pub(in super::super) fn workspace(&self) -> io::Result<()> {
        for access in [MemberAccess::Tool, MemberAccess::NoRoles] {
            service::start(self.home, self.endpoint, access, self.device.name())?;

            let test = format!("WorkspaceTests/test_{}", access.gallery_state());
            self.device.check(&test)?;
        }

        Ok(())
    }
}
