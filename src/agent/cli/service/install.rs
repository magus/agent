use std::io;

pub(super) fn install(argument_list: &[String]) -> io::Result<()> {
    match argument_list {
        [] => agent_client::service::install(),
        _ => Err(super::run::unsupported_arguments()),
    }
}
