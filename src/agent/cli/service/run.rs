use super::device::Device;
use super::install::Install;
use clap::{Args, Subcommand};
use std::io;

#[derive(Args)]
pub(crate) struct Service {
    #[command(subcommand)]
    command: Option<Command>,
}

impl Service {
    pub(crate) fn run(self) -> io::Result<()> {
        match self.command {
            None => agent_client::service::run(),
            Some(Command::Install(install)) => install.run(),
            Some(Command::Device(device)) => device.run(),
        }
    }
}

#[derive(Subcommand)]
enum Command {
    /// Start the service now and at login
    Install(Install),
    /// Send a device request as the service
    Device(Device),
}
