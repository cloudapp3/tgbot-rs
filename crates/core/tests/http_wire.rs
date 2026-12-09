//! End-to-end TCP wire tests for [`tgbot_rs::transport::HttpTransport`]:
//! verifies real HTTP framing for single-pass JSON, top-level multipart PNG
//! uploads, nested `attach://` media-group uploads, chunked `getFile`
//! streaming downloads, and Bot Token redaction on failure.

#![cfg(feature = "http")]

use std::sync::Arc;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use tgbot_rs::methods::{SendDocumentParams, SendMediaGroupParams, SendMessageParams};
use tgbot_rs::transport::HttpTransport;
use tgbot_rs::types::{InputMediaAudioUnion, InputMediaPhoto};
use tgbot_rs::{Bot, Error, InputFile};

/// Read a complete HTTP/1.1 request (headers + `Content-Length` body) from a test socket.
async fn read_http_request(stream: &mut tokio::net::TcpStream) -> (String, Vec<u8>) {
    let mut buf = Vec::with_capacity(4096);
    let mut tmp = [0u8; 2048];
    let header_end = loop {
        let n = stream.read(&mut tmp).await.unwrap();
        assert!(n > 0, "unexpected EOF before HTTP headers completed");
        buf.extend_from_slice(&tmp[..n]);
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break pos + 4;
        }
    };
    let headers = String::from_utf8_lossy(&buf[..header_end]).into_owned();
    let content_length = headers
        .lines()
        .find_map(|line| {
            let (k, v) = line.split_once(':')?;
            k.eq_ignore_ascii_case("content-length")
                .then(|| v.trim().parse::<usize>().unwrap())
        })
        .unwrap_or(0);

    while buf.len() < header_end + content_length {
        let n = stream.read(&mut tmp).await.unwrap();
        assert!(n > 0, "unexpected EOF reading HTTP request body");
        buf.extend_from_slice(&tmp[..n]);
    }
    let body = buf[header_end..header_end + content_length].to_vec();
    (headers, body)
}

#[tokio::test]
async fn http_transport_sends_single_pass_json_and_top_level_and_nested_multipart() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let token = "999888:SECRET_TEST_TOKEN";

    let server = tokio::spawn(async move {
        // 1) Pure JSON `sendMessage`
        let (mut sock1, _) = listener.accept().await.unwrap();
        let (h1, b1) = read_http_request(&mut sock1).await;
        assert!(h1.starts_with("POST /bot999888:SECRET_TEST_TOKEN/sendMessage HTTP/1.1\r\n"));
        assert!(
            h1.to_ascii_lowercase()
                .contains("content-type: application/json\r\n")
        );
        let json1: serde_json::Value = serde_json::from_slice(&b1).unwrap();
        assert_eq!(json1, serde_json::json!({"chat_id": 42, "text": "ping"}));

        let reply = br#"{"ok":true,"result":{"message_id":1,"date":1758847200,"chat":{"id":42,"type":"private"}}}"#;
        let resp1 = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            reply.len()
        );
        sock1.write_all(resp1.as_bytes()).await.unwrap();
        sock1.write_all(reply).await.unwrap();

        // 2) Top-level Multipart `sendDocument` (zero-disk PNG upload)
        let (mut sock2, _) = listener.accept().await.unwrap();
        let (h2, b2) = read_http_request(&mut sock2).await;
        assert!(h2.starts_with("POST /bot999888:SECRET_TEST_TOKEN/sendDocument HTTP/1.1\r\n"));
        assert!(
            h2.to_ascii_lowercase()
                .contains("content-type: multipart/form-data; boundary=")
        );
        let body2_str = String::from_utf8_lossy(&b2);
        assert!(
            body2_str
                .contains("Content-Disposition: form-data; name=\"chat_id\"\r\n\r\n-100777\r\n")
        );
        assert!(
            body2_str
                .contains("Content-Disposition: form-data; name=\"caption\"\r\n\r\nBench Card\r\n")
        );
        let expected_part = b"Content-Disposition: form-data; name=\"document\"; filename=\"card.png\"\r\nContent-Type: image/png\r\n\r\n\x89PNG_PAYLOAD\r\n";
        assert!(
            b2.windows(expected_part.len()).any(|w| w == expected_part),
            "binary PNG part missing from multipart wire body"
        );
        sock2.write_all(resp1.as_bytes()).await.unwrap();
        sock2.write_all(reply).await.unwrap();

        // 3) Nested `attach://` Multipart `sendMediaGroup`
        let (mut sock3, _) = listener.accept().await.unwrap();
        let (h3, b3) = read_http_request(&mut sock3).await;
        assert!(h3.starts_with("POST /bot999888:SECRET_TEST_TOKEN/sendMediaGroup HTTP/1.1\r\n"));
        let body3_str = String::from_utf8_lossy(&b3);
        assert!(body3_str.contains("\"media\":\"attach://file_0\""));
        assert!(body3_str.contains(
            "Content-Disposition: form-data; name=\"file_0\"; filename=\"p0.png\"\r\nContent-Type: image/png\r\n\r\nIMG0\r\n"
        ));
        let group_reply = br#"{"ok":true,"result":[{"message_id":2,"date":1758847200,"chat":{"id":42,"type":"private"}}]}"#;
        let resp3 = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            group_reply.len()
        );
        sock3.write_all(resp3.as_bytes()).await.unwrap();
        sock3.write_all(group_reply).await.unwrap();
    });

    let endpoint = format!("http://{addr}");
    let bot = Bot::with_transport(
        token,
        Arc::new(HttpTransport::with_endpoint(&endpoint, token)),
    );

    let m1 = bot
        .send_message(&SendMessageParams::new(42i64, "ping"))
        .await
        .unwrap();
    assert_eq!(m1.message_id, 1);

    let m2 = bot
        .send_document(
            &SendDocumentParams::new(
                -100777i64,
                InputFile::bytes("card.png", b"\x89PNG_PAYLOAD".to_vec()),
            )
            .caption("Bench Card"),
        )
        .await
        .unwrap();
    assert_eq!(m2.message_id, 1);

    let m3 = bot
        .send_media_group(&SendMediaGroupParams::new(
            42i64,
            vec![InputMediaAudioUnion::InputMediaPhoto(Box::new(
                InputMediaPhoto {
                    media: InputFile::bytes("p0.png", b"IMG0".to_vec()),
                    ..Default::default()
                },
            ))],
        ))
        .await
        .unwrap();
    assert_eq!(m3.len(), 1);

    server.await.unwrap();
}

#[tokio::test]
async fn http_transport_streams_file_downloads_and_redacts_tokens_on_errors() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let token = "777666:ULTRA_SECRET_TOKEN";

    let server = tokio::spawn(async move {
        // 1) Chunked 200 OK binary file stream
        let (mut sock1, _) = listener.accept().await.unwrap();
        let (h1, _) = read_http_request(&mut sock1).await;
        assert!(h1.starts_with(
            "GET /file/bot777666:ULTRA_SECRET_TOKEN/documents/bench_card.png HTTP/1.1\r\n"
        ));
        sock1
            .write_all(
                b"HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n",
            )
            .await
            .unwrap();
        sock1.write_all(b"4\r\n\x89PNG\r\n").await.unwrap();
        sock1.write_all(b"6\r\n_CHUNK\r\n").await.unwrap();
        sock1.write_all(b"0\r\n\r\n").await.unwrap();

        // 2) 404 JSON error envelope from Telegram file server
        let (mut sock2, _) = listener.accept().await.unwrap();
        let _ = read_http_request(&mut sock2).await;
        let err_json = br#"{"ok":false,"error_code":404,"description":"Not Found"}"#;
        let resp2 = format!(
            "HTTP/1.1 404 Not Found\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            err_json.len()
        );
        sock2.write_all(resp2.as_bytes()).await.unwrap();
        sock2.write_all(err_json).await.unwrap();
    });

    let endpoint = format!("http://{addr}");
    let bot = Bot::with_transport(
        token,
        Arc::new(HttpTransport::with_endpoint(&endpoint, token)),
    );

    // Leading slash is normalized automatically; chunks stream in order.
    let mut stream = bot
        .download_file_stream("/documents/bench_card.png")
        .await
        .unwrap();
    let mut seen_chunks = Vec::new();
    while let Some(chunk) = stream.next_chunk().await.unwrap() {
        seen_chunks.extend_from_slice(&chunk);
    }
    assert_eq!(seen_chunks, b"\x89PNG_CHUNK");

    // 404 JSON envelope surfaces as structured `Error::Api`.
    let not_found = bot.download_file("missing.png").await.unwrap_err();
    assert!(matches!(not_found, Error::Api { code: 404, .. }));

    server.await.unwrap();

    // Closed port / connection failure must redact the bot token from reqwest URL errors.
    let dead_err = bot.download_file("documents/any.png").await.unwrap_err();
    let msg = dead_err.to_string();
    assert!(
        !msg.contains(token),
        "token leaked in download error: {msg}"
    );
    assert!(msg.contains("<redacted>"), "expected <redacted> in: {msg}");
}
