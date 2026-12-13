use super::super::Context;
use crate::service::screen_gallery::welcome;
use std::io;

impl Context<'_> {
    pub(in super::super) fn welcome(&self) -> io::Result<()> {
        welcome::service::start(self.home, self.endpoint)?;

        let welcome = self.device.check("WelcomeTests/test_welcome");
        welcome.and(self.device.verify_retired_link())
    }
}
