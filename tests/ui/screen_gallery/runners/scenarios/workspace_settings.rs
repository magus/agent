use super::super::{Context, EstimatedSeconds};
use crate::service::screen_gallery::workspace_settings;
use std::io;

pub(in super::super) const ESTIMATED_SECONDS: EstimatedSeconds = EstimatedSeconds { iphone: 26 };

pub(in super::super) fn run(context: &Context<'_>) -> io::Result<()> {
    workspace_settings::service::start(context.home, context.endpoint)?;

    context
        .device
        .check("WorkspaceSettingsTests/test_workspace_settings")?;

    let clipboard = context.device.clipboard()?;
    workspace_settings::service::check(context.home, clipboard)
}
