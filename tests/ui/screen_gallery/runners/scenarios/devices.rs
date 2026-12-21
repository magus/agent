use super::super::{Context, EstimatedSeconds};
use crate::service::screen_gallery::devices::service;
use std::{fs, io};

pub(in super::super) const ESTIMATED_SECONDS: EstimatedSeconds = EstimatedSeconds { iphone: 105 };

pub(in super::super) fn run(context: &Context<'_>) -> io::Result<()> {
    let mut result = Ok(());
    for case in [
        "devices",
        "device_requests",
        "device_errors",
        "last_admin",
        "devices_empty",
    ] {
        let home = context.home.join(case);
        fs::create_dir(&home)?;
        service::start(&home, context.endpoint, case, context.device.name())?;

        let test = format!("DevicesTests/test_{case}");
        let outcome = context.device.check(&test).and_then(|()| {
            if case == "devices" {
                service::check_invite(&home, context.device.clipboard()?)?;
            }
            service::check(&home, case)
        });
        result = result.and(outcome);
    }
    result
}
