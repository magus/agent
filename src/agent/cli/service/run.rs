use super::{device, install};
use std::io;

pub(crate) fn run(argument_list: &[String]) -> io::Result<()> {
    match argument_list {
        [] => agent_client::service::run(),
        [action, rest @ ..] if action == "install" => install::install(rest),
        [action, rest @ ..] if action == "device" => device::device(rest),
        [flag] if flag == "-h" || flag == "--help" => {
            let usage = crate::core::dedent(
                "
                Usage:
                  agent service
                  agent service install
                  agent service device REQUEST.json
                ",
            );
            println!("{usage}");
            Ok(())
        }
        _ => Err(unsupported_arguments()),
    }
}

pub(super) fn unsupported_arguments() -> io::Error {
    io::Error::other("Unsupported arguments. Use agent service --help.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_both_help_flags() {
        for flag in ["-h", "--help"] {
            assert!(run(&[flag.into()]).is_ok());
        }
    }

    #[test]
    fn rejects_invalid_service_arguments() {
        for args in [
            vec!["unknown"],
            vec!["device"],
            vec!["device", "one", "two"],
            vec!["install", "extra"],
        ] {
            let argument_list: Vec<_> = args.into_iter().map(String::from).collect();
            assert_eq!(
                run(&argument_list).unwrap_err().to_string(),
                unsupported_arguments().to_string()
            );
        }
    }
}
