use std::io;
use std::path::PathBuf;

#[derive(clap::Args)]
pub(super) struct Device {
    #[arg(value_name = "REQUEST.json")]
    request: PathBuf,
}

impl Device {
    pub(super) fn run(self) -> io::Result<()> {
        agent_client::service::device_request(&self.request)
    }
}
