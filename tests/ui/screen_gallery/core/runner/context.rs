use super::device::Device;
use std::path::Path;

pub(super) struct Context<'a> {
    pub home: &'a Path,
    pub endpoint: &'a Path,
    pub device: &'a dyn Device,
}
