use crate::Cli;
use clap::CommandFactory;
use std::io;

#[derive(clap::Args)]
pub(crate) struct Client {}

impl Client {
    pub(crate) fn run(self) -> io::Result<()> {
        let mut cli = Cli::command();

        cli.build();

        let client = cli
            .find_subcommand_mut("client")
            .expect("registered client command");

        client.print_help()
    }
}
