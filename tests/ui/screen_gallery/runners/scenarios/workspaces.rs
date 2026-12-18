use super::super::{Context, EstimatedSeconds};
use crate::service::screen_gallery::workspaces;
use std::io;

pub(in super::super) const ESTIMATED_SECONDS: EstimatedSeconds = EstimatedSeconds { iphone: 20 };

pub(in super::super) fn run(context: &Context<'_>) -> io::Result<()> {
    workspaces::service::start(context.home, context.endpoint)?;

    context.device.check("WorkspacesTests/test_workspaces")
}
