use std::cell::Cell;
use std::io;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll};
use std::time::SystemTime;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};

/// Notes when bytes arrive. A large message on a slow network is not silence.
pub(in crate::devices) struct HeardStream<Stream> {
    stream: Stream,
    /// The wall clock keeps counting while a Mac sleeps, so a dead connection ends soon after it wakes.
    pub last_heard: Rc<Cell<SystemTime>>,
}

impl<Stream> HeardStream<Stream> {
    pub fn new(stream: Stream) -> Self {
        Self {
            stream,
            last_heard: Rc::new(Cell::new(SystemTime::now())),
        }
    }
}

impl<Stream: AsyncRead + Unpin> AsyncRead for HeardStream<Stream> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        context: &mut Context,
        buffer: &mut ReadBuf,
    ) -> Poll<io::Result<()>> {
        let before = buffer.filled().len();
        let result = Pin::new(&mut self.stream).poll_read(context, buffer);
        if buffer.filled().len() > before {
            self.last_heard.set(SystemTime::now());
        }
        result
    }
}

impl<Stream: AsyncWrite + Unpin> AsyncWrite for HeardStream<Stream> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        context: &mut Context,
        bytes: &[u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.stream).poll_write(context, bytes)
    }

    fn poll_flush(mut self: Pin<&mut Self>, context: &mut Context) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_flush(context)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, context: &mut Context) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_shutdown(context)
    }
}

#[test]
fn part_of_a_message_counts_as_hearing_from_the_other_side() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let runtime = tokio::runtime::Builder::new_current_thread().build();
    runtime.unwrap().block_on(async {
        let (near, mut far) = tokio::io::duplex(64);
        let mut stream = HeardStream::new(near);
        stream.last_heard.set(SystemTime::UNIX_EPOCH);
        far.write_all(b"part").await.unwrap();
        assert_eq!(stream.last_heard.get(), SystemTime::UNIX_EPOCH);
        stream.read_exact(&mut [0; 4]).await.unwrap();
        assert!(stream.last_heard.get() > SystemTime::UNIX_EPOCH);
    });
}
