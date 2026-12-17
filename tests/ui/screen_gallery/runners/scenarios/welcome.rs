use super::super::{Context, EstimatedSeconds};
use crate::service::screen_gallery::welcome;
use std::io;

pub(in super::super) const ESTIMATED_SECONDS: EstimatedSeconds = EstimatedSeconds { iphone: 28 };

pub(in super::super) fn run(context: &Context<'_>) -> io::Result<()> {
    welcome::service::start(context.home, context.endpoint)?;

    let welcome = context.device.check("WelcomeTests/test_welcome");
    welcome.and(context.device.verify_retired_link())
}
