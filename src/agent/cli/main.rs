mod client;
mod service;

use clap::{Parser, Subcommand};
use std::io;

#[derive(Parser)]
#[command(name = "agent", bin_name = "agent", disable_help_subcommand = true)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Run and manage the workspace service
    Service(service::Service),
    /// Workspace client commands
    Client(client::Client),
}

fn main() {
    if let Err(error) = run() {
        eprintln!("Agent: {error}");
        std::process::exit(1);
    }
}

fn run() -> io::Result<()> {
    match Cli::parse().command {
        Some(Command::Service(service)) => service.run(),
        Some(Command::Client(client)) => client.run(),
        None => Err(io::Error::other(
            "Open Agent.app to use the native interface.",
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn validates_command_definitions() {
        Cli::command().debug_assert();
    }

    #[test]
    fn accepts_service_commands() {
        for args in [
            vec!["agent", "service"],
            vec!["agent", "service", "install"],
            vec!["agent", "service", "device", "request.json"],
        ] {
            assert!(matches!(
                Cli::try_parse_from(args).unwrap().command,
                Some(Command::Service(_))
            ));
        }
    }

    #[test]
    fn rejects_missing_and_extra_arguments() {
        use clap::error::ErrorKind;

        let missing = Cli::try_parse_from(["agent", "service", "device"])
            .err()
            .unwrap();
        assert_eq!(missing.kind(), ErrorKind::MissingRequiredArgument);

        for args in [
            vec!["agent", "client", "pair"],
            vec!["agent", "service", "install", "extra"],
            vec!["agent", "service", "device", "request.json", "extra"],
        ] {
            assert!(Cli::try_parse_from(args).is_err());
        }
    }
}
