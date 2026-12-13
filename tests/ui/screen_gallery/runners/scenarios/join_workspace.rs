use super::super::Context;
use crate::service::screen_gallery::join_workspace;
use std::io;

pub(in super::super) fn join_workspace(context: &Context<'_>) -> io::Result<()> {
    join_workspace::service::start(context.home, context.endpoint)?;

    context
        .device
        .check("JoinWorkspaceTests/test_join_workspace")
}
