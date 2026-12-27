//! what the generated client puts on the wire, read by a local listener

use dtz_billing::apis::list_transactions;
use dtz_config::Configuration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// the first line of the request `list_transactions` sends
async fn request_line(start: Option<&str>, end: Option<&str>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let config = Configuration {
        base_path: Some(format!("http://{}", listener.local_addr().unwrap())),
        ..Default::default()
    };
    let server = tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let mut head = Vec::new();
        while !head.ends_with(b"\r\n\r\n") {
            head.push(stream.read_u8().await.unwrap());
        }
        stream
            .write_all(b"HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n[]")
            .await
            .unwrap();
        String::from_utf8(head).unwrap()
    });
    let date = |text: &str| text.parse::<jiff::Timestamp>().unwrap();
    list_transactions(&config, start.map(date), end.map(date), None, None)
        .await
        .unwrap();
    let head = server.await.unwrap();
    head.lines().next().unwrap().to_string()
}

const AT: &str = "2026-12-27T17:00:00.123456Z";

#[tokio::test]
async fn the_start_is_sent_as_rfc3339() {
    let line = request_line(Some(AT), None).await;
    assert!(
        line.ends_with("/transaction?start=2026-12-27T17%3A00%3A00.123456Z HTTP/1.1"),
        "{line}"
    );
}

#[tokio::test]
async fn the_end_is_sent_as_rfc3339() {
    let line = request_line(None, Some(AT)).await;
    assert!(
        line.ends_with("/transaction?end=2026-12-27T17%3A00%3A00.123456Z HTTP/1.1"),
        "{line}"
    );
}
