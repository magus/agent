use std::io;

pub(super) fn device(argument_list: &[String]) -> io::Result<()> {
    match argument_list {
        [path] => agent_client::service::device_request(path),
        _ => Err(super::run::unsupported_arguments()),
    }
}
