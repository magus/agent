use super::link_message::LinkRequest;
use super::service_link::{LinkAnswer, ServiceLink};
use crate::devices::file_transfer::StreamRequest;
use std::io::{self, Read, Write};
use std::sync::Arc;
use std::time::Duration;

const CHUNK_SIZE: usize = 1024 * 1024;
/// Scanning or checking a large folder takes a while. A dead connection fails sooner by itself.
const ANSWER_LIMIT: Duration = Duration::from_secs(600);

/// One file transfer with a Mac over its open connection.
pub(in crate::devices) struct LinkChannel {
    link: Arc<ServiceLink>,
    transfer: u64,
    unsent: Vec<u8>,
}

impl LinkChannel {
    pub fn open(link: Arc<ServiceLink>, request: StreamRequest) -> io::Result<Self> {
        let transfer = link.new_id();
        let open = LinkRequest::OpenTransfer { transfer, request };
        link.send(&open, &[])?.wait(ANSWER_LIMIT)?;
        Ok(Self {
            link,
            transfer,
            unsent: Vec::new(),
        })
    }

    fn ask(&self, request: &LinkRequest, bytes: &[u8]) -> io::Result<LinkAnswer> {
        self.link.send(request, bytes)?.wait(ANSWER_LIMIT)
    }
}

impl Read for LinkChannel {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.flush()?;
        let transfer = self.transfer;
        let size = buffer.len().min(CHUNK_SIZE);
        let bytes = self
            .ask(&LinkRequest::ReadTransfer { transfer, size }, &[])?
            .bytes;
        let target = buffer
            .get_mut(..bytes.len())
            .ok_or_else(|| io::Error::other("The Mac sent more than it was asked for."))?;
        target.copy_from_slice(&bytes);
        Ok(bytes.len())
    }
}

impl Write for LinkChannel {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let count = bytes.len().min(CHUNK_SIZE - self.unsent.len());
        self.unsent.extend_from_slice(&bytes[..count]);
        if self.unsent.len() == CHUNK_SIZE {
            self.flush()?;
        }
        Ok(count)
    }

    fn flush(&mut self) -> io::Result<()> {
        if self.unsent.is_empty() {
            return Ok(());
        }
        let unsent = std::mem::take(&mut self.unsent);
        let transfer = self.transfer;
        self.ask(&LinkRequest::WriteTransfer { transfer }, &unsent)?;
        Ok(())
    }
}

impl Drop for LinkChannel {
    fn drop(&mut self) {
        let transfer = self.transfer;
        let _ = self
            .link
            .send(&LinkRequest::CloseTransfer { transfer }, &[]);
    }
}
