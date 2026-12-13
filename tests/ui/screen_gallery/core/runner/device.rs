use std::{io, process::Output};

pub(super) trait Device {
    fn check(&self, test: &str) -> io::Result<()>;
    fn verify_retired_link(&self) -> io::Result<()>;
    fn clipboard(&self) -> io::Result<Output>;
    fn name(&self) -> &'static str;
}
