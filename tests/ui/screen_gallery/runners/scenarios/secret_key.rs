use super::super::{Context, EstimatedSeconds};
use crate::service::screen_gallery::secret_key;
use std::io;

pub(in super::super) const ESTIMATED_SECONDS: EstimatedSeconds = EstimatedSeconds { iphone: 33 };

pub(in super::super) fn run(context: &Context<'_>) -> io::Result<()> {
    let creations = secret_key::service::start(context.home, context.endpoint)?;

    context.device.check("SecretKeyTests/test_secret_key")?;

    let clipboard = context.device.clipboard()?;
    creations.check(clipboard)
}
