// SPDX-License-Identifier: GPL-3.0-or-later

use a7n_ipc::{ErrorKind, Event, IpcConnection, IpcError, Response, Topic};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::{broadcast, mpsc};

use crate::command::Command;

pub(super) async fn serve<S: AsyncRead + AsyncWrite + Unpin>(
    connection: &mut IpcConnection<S>,
    commands: &mpsc::Sender<Command>,
    mut events: broadcast::Receiver<Event>,
    topics: &[Topic],
) {
    if connection
        .write_response(&Response::Subscribed)
        .await
        .is_err()
    {
        return;
    }
    loop {
        let event = tokio::select! {
            () = commands.closed() => return,
            request = connection.read_request_untimed() => {
                if !matches!(request, Err(IpcError::Io(ref error)) if error.kind() == std::io::ErrorKind::UnexpectedEof) {
                    let _ = connection.write_response(&Response::Error {
                        kind: ErrorKind::InvalidRequest,
                        message: "no requests allowed after Subscribe".into(),
                    }).await;
                }
                return;
            },
            event = events.recv() => match event {
                Ok(event) => event,
                Err(broadcast::error::RecvError::Lagged(missed)) => Event::Lagged { missed },
                Err(broadcast::error::RecvError::Closed) => return,
            },
        };
        if matches_topic(&event, topics)
            && connection
                .write_response(&Response::Event(event))
                .await
                .is_err()
        {
            return;
        }
    }
}

fn matches_topic(event: &Event, topics: &[Topic]) -> bool {
    topics.is_empty() || event.topic().is_none_or(|topic| topics.contains(&topic))
}

#[cfg(test)]
mod tests;
