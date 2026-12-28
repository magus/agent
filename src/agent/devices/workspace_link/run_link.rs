use super::heard_stream::HeardStream;
use futures_util::{SinkExt, StreamExt};
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::time::{interval, sleep};
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::{Bytes, Message};

const PING_INTERVAL: Duration = Duration::from_secs(10);
const LONGEST_SILENCE: Duration = Duration::from_secs(25);

/// Sends and receives messages until the connection ends or the other side goes silent.
pub(in crate::devices) async fn run_link<Stream: AsyncRead + AsyncWrite + Unpin>(
    socket: WebSocketStream<HeardStream<Stream>>,
    mut outgoing: UnboundedReceiver<Vec<u8>>,
    mut receive: impl FnMut(Bytes),
) {
    let last_heard = socket.get_ref().last_heard.clone();
    let (mut sender, mut receiver) = socket.split();

    let write = async {
        let mut ping = interval(PING_INTERVAL);
        loop {
            let message = tokio::select! {
                message = outgoing.recv() => match message {
                    Some(message) => Message::binary(message),
                    None => return,
                },
                _ = ping.tick() => Message::Ping(Bytes::new()),
            };
            if sender.send(message).await.is_err() {
                return;
            }
        }
    };
    let read = async {
        while let Some(Ok(message)) = receiver.next().await {
            if let Message::Binary(bytes) = message {
                receive(bytes);
            }
        }
    };
    let watch = async {
        while last_heard.get().elapsed().unwrap_or_default() < LONGEST_SILENCE {
            sleep(Duration::from_secs(1)).await;
        }
    };
    tokio::select! {
        () = write => {}
        () = read => {}
        () = watch => {}
    }
}
