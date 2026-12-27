use super::super::{Context, EstimatedSeconds};
use crate::service::screen_gallery::clients::service;
use std::{fs, io};

pub(in super::super) const ESTIMATED_SECONDS: EstimatedSeconds = EstimatedSeconds { iphone: 16 };

pub(in super::super) fn run(context: &Context<'_>) -> io::Result<()> {
    let mut result = Ok(());
    for case in ["clients", "clients_empty"] {
        let home = context.home.join(case);
        fs::create_dir(&home)?;
        service::start(&home, context.endpoint, case, context.device)?;

        let outcome = context.device.check(&format!("ClientsTests/test_{case}"));
        result = result.and(outcome);
    }
    result
}
