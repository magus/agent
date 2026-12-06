use std::io;

#[derive(clap::Args)]
pub(super) struct Install {}

impl Install {
    pub(super) fn run(self) -> io::Result<()> {
        agent_client::service::install()
    }
}
