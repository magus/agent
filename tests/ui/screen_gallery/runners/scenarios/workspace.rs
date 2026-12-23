use super::super::{Context, EstimatedSeconds};
use crate::service::screen_gallery::workspace;
use crate::service::screen_gallery::workspace::service::MemberAccess;
use std::io;

pub(in super::super) const ESTIMATED_SECONDS: EstimatedSeconds = EstimatedSeconds { iphone: 50 };

pub(in super::super) fn run(context: &Context<'_>) -> io::Result<()> {
    let mut result = Ok(());

    for access in [MemberAccess::Tool, MemberAccess::NoRoles] {
        let ready = workspace::service::start(
            context.home,
            context.endpoint,
            access,
            context.device.name(),
        );

        let test = format!("WorkspaceTests/test_{}", access.gallery_state());
        let outcome = ready.and_then(|()| context.device.check(&test));
        result = result.and(outcome);
    }

    // Both apps share this check. The iPhone tests finish before the Mac tests.
    if context.device.name() == "iPhone" {
        let ready = workspace::service::start_outage(context.home, context.endpoint);
        let outcome =
            ready.and_then(|()| context.device.check("WorkspaceTests/test_service_outage"));
        result = result.and(outcome);
    }

    result
}
