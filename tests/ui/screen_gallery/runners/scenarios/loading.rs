use super::super::{Context, EstimatedSeconds};
use crate::service::screen_gallery::{clients, devices};
use std::{fs, io};

pub(in super::super) const ESTIMATED_SECONDS: EstimatedSeconds = EstimatedSeconds { iphone: 24 };

pub(in super::super) fn run(context: &Context<'_>) -> io::Result<()> {
    context.device.set_reduce_motion(true)?;
    let result = check_devices(context).and(check_clients(context));
    result.and(context.device.set_reduce_motion(false))
}

fn check_devices(context: &Context<'_>) -> io::Result<()> {
    let home = context.home.join("devices");
    fs::create_dir(&home)?;
    devices::service::start(&home, context.endpoint, "loading", context.device)?;
    context.device.check("DevicesTests/test_loading")
}

fn check_clients(context: &Context<'_>) -> io::Result<()> {
    let home = context.home.join("clients");
    fs::create_dir(&home)?;
    clients::service::start(&home, context.endpoint, "loading", context.device)?;
    context.device.check("ClientsTests/test_loading")
}
