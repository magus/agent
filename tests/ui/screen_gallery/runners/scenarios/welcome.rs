use super::super::welcome as service;
use super::Scenarios;
use std::io;

impl Scenarios<'_> {
    pub(super) fn welcome(&self) -> io::Result<()> {
        service::start(self.home, self.endpoint)?;

        let welcome = self.device.check("WelcomeTests/test_welcome");
        welcome.and(self.device.verify_retired_link())
    }
}
