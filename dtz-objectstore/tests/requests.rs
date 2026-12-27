//! what the generated client puts on the wire, read by a local listener

use dtz_config::Configuration;
use dtz_objectstore::apis::{PutObjectHeaders, put_object};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// the head of the request `put_object` sends
async fn request_head(path: &str, headers: PutObjectHeaders) -> String {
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
            .write_all(b"HTTP/1.1 201 Created\r\ncontent-length: 0\r\nconnection: close\r\n\r\n")
            .await
            .unwrap();
        String::from_utf8(head).unwrap()
    });
    put_object(&config, path, None, Some(headers))
        .await
        .unwrap();
    server.await.unwrap()
}

/// the value of a header, if the request has it
fn header<'a>(head: &'a str, name: &str) -> Option<&'a str> {
    head.lines().find_map(|line| {
        let (key, value) = line.split_once(": ")?;
        key.eq_ignore_ascii_case(name).then_some(value)
    })
}

#[tokio::test]
async fn the_expiry_is_sent_as_rfc3339() {
    let at = "2026-12-27T17:00:00.123456+01:00";
    let headers = PutObjectHeaders {
        x_dtz_expire_at: Some(at.parse().unwrap()),
        ..Default::default()
    };
    let head = request_head("file.txt", headers).await;
    assert_eq!(
        header(&head, "X-DTZ-EXPIRE-AT"),
        Some("2026-12-27T16:00:00.123456Z")
    );
}

#[tokio::test]
async fn only_the_headers_that_are_set_are_sent() {
    let headers = PutObjectHeaders {
        x_dtz_expire_in: Some("P1D".to_string()),
        ..Default::default()
    };
    let head = request_head("file.txt", headers).await;
    assert_eq!(header(&head, "X-DTZ-EXPIRE-IN"), Some("P1D"));
    assert_eq!(header(&head, "X-DTZ-EXPIRE-AT"), None);
}

#[tokio::test]
async fn a_path_parameter_is_percent_encoded() {
    let head = request_head("dir/a b+100%.txt", PutObjectHeaders::default()).await;
    let path = head.split(' ').nth(1).unwrap();
    assert!(path.ends_with("/obj/dir%2Fa%20b%2B100%25.txt"), "{path}");
}
