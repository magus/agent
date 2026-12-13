use super::super::secret_key as service;
use super::Scenarios;
use std::io;

impl Scenarios<'_> {
    pub(super) fn secret_key(&self) -> io::Result<()> {
        let creations = service::start(self.home, self.endpoint)?;

        self.device.check("SecretKeyTests/test_secret_key")?;

        let clipboard = self.device.clipboard()?;
        creations.check(clipboard);
        Ok(())
    }
}
