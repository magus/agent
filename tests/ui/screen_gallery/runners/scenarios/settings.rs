use super::super::{Context, EstimatedSeconds};
use crate::service::screen_gallery::isolated_service;
use std::io;

pub(in super::super) const ESTIMATED_SECONDS: EstimatedSeconds = EstimatedSeconds { iphone: 0 };

pub(in super::super) fn run(context: &Context<'_>) -> io::Result<()> {
    isolated_service::start(context.home, context.endpoint, |_, _| Ok(()))?;
    context.device.check("SettingsTests/test_settings")
}
