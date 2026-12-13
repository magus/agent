use super::super::Context;
use crate::service::screen_gallery::secret_key;
use std::io;

impl Context<'_> {
    pub(in super::super) fn secret_key(&self) -> io::Result<()> {
        let creations = secret_key::service::start(self.home, self.endpoint)?;

        self.device.check("SecretKeyTests/test_secret_key")?;

        let clipboard = self.device.clipboard()?;
        creations.check(clipboard);
        Ok(())
    }
}
