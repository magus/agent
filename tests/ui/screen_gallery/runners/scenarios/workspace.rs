use super::super::Context;
use crate::service::screen_gallery::workspace;
use crate::service::screen_gallery::workspace::service::MemberAccess;
use std::io;

pub(in super::super) fn workspace(context: &Context<'_>) -> io::Result<()> {
    for access in [MemberAccess::Tool, MemberAccess::NoRoles] {
        workspace::service::start(
            context.home,
            context.endpoint,
            access,
            context.device.name(),
        )?;

        let test = format!("WorkspaceTests/test_{}", access.gallery_state());
        context.device.check(&test)?;
    }

    Ok(())
}
