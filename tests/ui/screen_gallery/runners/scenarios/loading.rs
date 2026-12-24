use super::super::{Context, EstimatedSeconds};
use crate::service::screen_gallery::devices::service;
use std::io;

pub(in super::super) const ESTIMATED_SECONDS: EstimatedSeconds = EstimatedSeconds { iphone: 14 };

pub(in super::super) fn run(context: &Context<'_>) -> io::Result<()> {
    let device = context.device;
    service::start(context.home, context.endpoint, "loading", device)?;

    device.set_reduce_motion(true)?;
    let result = device.check("DevicesTests/test_loading");
    result.and(device.set_reduce_motion(false))
}
