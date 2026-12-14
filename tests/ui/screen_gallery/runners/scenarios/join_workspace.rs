use super::super::{Context, EstimatedSeconds};
use crate::service::screen_gallery::join_workspace;
use std::io;

pub(in super::super) const ESTIMATED_SECONDS: EstimatedSeconds = EstimatedSeconds { iphone: 47 };

pub(in super::super) fn run(context: &Context<'_>) -> io::Result<()> {
    join_workspace::service::start(context.home, context.endpoint)?;

    context
        .device
        .check("JoinWorkspaceTests/test_join_workspace")
}
