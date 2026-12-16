use super::super::{Context, EstimatedSeconds};
use std::io;

pub(in super::super) const ESTIMATED_SECONDS: EstimatedSeconds = EstimatedSeconds { iphone: 3 };

pub(in super::super) fn run(context: &Context<'_>) -> io::Result<()> {
    context.device.check("ToastTests/test_toast")
}
