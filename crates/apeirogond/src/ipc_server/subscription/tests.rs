// SPDX-License-Identifier: GPL-3.0-or-later

use a7n_ipc::{IpcClient, Request};
use tokio::io::DuplexStream;

use super::*;
use crate::daemon::EVENT_QUEUE_CAPACITY;

const STREAM_CAPACITY: usize = a7n_ipc::MAX_LINE_LENGTH;

async fn connections() -> (IpcClient<DuplexStream>, IpcConnection<DuplexStream>) {
    let (client, server) = tokio::io::duplex(STREAM_CAPACITY);
    let (client, server) = tokio::join!(
        IpcClient::connect_stream(client),
        IpcConnection::accept_stream(server)
    );
    (client.unwrap(), server.unwrap())
}

#[tokio::test]
async fn serve_lagging_subscriber_reports_loss_without_blocking_publisher() {
    // Arrange
    let (client, mut connection) = connections().await;
    let (commands, _command_rx) = mpsc::channel(1);
    let (events, receiver) = broadcast::channel(EVENT_QUEUE_CAPACITY);
    let server = tokio::spawn(async move {
        assert!(matches!(
            connection.read_request().await.unwrap(),
            Request::Subscribe { .. }
        ));
        serve(&mut connection, &commands, receiver, &[]).await;
    });

    // Act
    // No receiver is polled during this synchronous burst.
    for _ in 0..=EVENT_QUEUE_CAPACITY {
        events.send(Event::Paused).unwrap();
    }
    let mut subscription = client.subscribe(&[]).await.unwrap();
    let first = subscription.next().await.unwrap();
    drop(events);
    for _ in 0..EVENT_QUEUE_CAPACITY {
        subscription.next().await.unwrap();
    }

    // Assert
    assert!(matches!(first, Event::Lagged { missed } if missed > 0));
    assert!(subscription.next().await.is_err());
    server.await.unwrap();
}

#[tokio::test]
async fn serve_topic_filter_delivers_selected_events_and_lagged() {
    // Arrange
    let (client, mut connection) = connections().await;
    let (commands, _command_rx) = mpsc::channel(1);
    let (events, receiver) = broadcast::channel(EVENT_QUEUE_CAPACITY);
    events.send(Event::Paused).unwrap();
    events.send(Event::Lagged { missed: 1 }).unwrap();
    events
        .send(Event::PeerConnected {
            machine: a7n_ipc::MachineId::try_from(&[1; a7n_ipc::MachineId::LEN][..]).unwrap(),
        })
        .unwrap();
    events.send(Event::Resumed).unwrap();
    drop(events);
    let server = tokio::spawn(async move {
        let Request::Subscribe { topics } = connection.read_request().await.unwrap() else {
            panic!("expected subscription");
        };
        serve(&mut connection, &commands, receiver, &topics).await;
    });

    // Act
    let mut subscription = client.subscribe(&[Topic::Desk]).await.unwrap();
    let first = subscription.next().await.unwrap();
    let second = subscription.next().await.unwrap();
    let third = subscription.next().await.unwrap();
    let end = subscription.next().await;

    // Assert
    assert_eq!(first, Event::Paused);
    assert_eq!(second, Event::Lagged { missed: 1 });
    assert_eq!(third, Event::Resumed);
    assert!(end.is_err());
    server.await.unwrap();
}

#[tokio::test]
async fn serve_connection_request_after_subscribe_rejects_and_closes() {
    // Arrange
    let (mut client, connection) = connections().await;
    let (commands, _command_rx) = mpsc::channel(1);
    let (events, _) = broadcast::channel(EVENT_QUEUE_CAPACITY);
    let server = tokio::spawn(super::super::serve_connection(connection, commands, events));
    assert!(matches!(
        client
            .request(&Request::Subscribe { topics: vec![] })
            .await
            .unwrap(),
        Response::Subscribed
    ));

    // Act
    let response = client.request(&Request::Status).await.unwrap();
    let end = client.request(&Request::Status).await;

    // Assert
    assert!(matches!(
        response,
        Response::Error {
            kind: ErrorKind::InvalidRequest,
            ..
        }
    ));
    assert!(end.is_err());
    server.await.unwrap();
}
