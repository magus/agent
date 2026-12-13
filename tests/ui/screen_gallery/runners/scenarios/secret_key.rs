use super::super::Context;
use crate::service::screen_gallery::secret_key;
use std::io;

pub(in super::super) fn secret_key(context: &Context<'_>) -> io::Result<()> {
    let creations = secret_key::service::start(context.home, context.endpoint)?;

    context.device.check("SecretKeyTests/test_secret_key")?;

    let clipboard = context.device.clipboard()?;
    creations.check(clipboard);
    Ok(())
}
