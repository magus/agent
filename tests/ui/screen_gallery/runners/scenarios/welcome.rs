use super::super::Context;
use crate::service::screen_gallery::welcome;
use std::io;

pub(in super::super) fn welcome(context: &Context<'_>) -> io::Result<()> {
    welcome::service::start(context.home, context.endpoint)?;

    let welcome = context.device.check("WelcomeTests/test_welcome");
    welcome.and(context.device.verify_retired_link())
}
