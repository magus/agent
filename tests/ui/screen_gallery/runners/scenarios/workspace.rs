use super::super::workspace::{self as service, MemberAccess};
use super::Scenarios;
use std::io;

impl Scenarios<'_> {
    pub(in super::super) fn workspace(&self) -> io::Result<()> {
        for access in [MemberAccess::Tool, MemberAccess::NoRoles] {
            service::start(self.home, self.endpoint, access, self.device.name())?;

            let test = format!("WorkspaceTests/test_{}", access.gallery_state());
            self.device.check(&test)?;
        }

        Ok(())
    }
}
