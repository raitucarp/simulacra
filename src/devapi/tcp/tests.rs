use super::framing::{encode, next_frame, FrameError, Framing};
use crate::devapi::testing::{dispatcher, TOKEN};
use serde_json::Value;
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};

const MAX: usize = 1024;

#[test]
fn newline_framing_splits_lines_and_waits_for_the_rest() {
    let mut buf = b"{\"a\":1}\r\n  {\"b\":2}\n{\"c\"".to_vec();
    assert_eq!(next_frame(&mut buf, MAX), Ok(Some((Framing::Lines, b"{\"a\":1}".to_vec()))));
    assert_eq!(next_frame(&mut buf, MAX), Ok(Some((Framing::Lines, b"{\"b\":2}".to_vec()))));
    assert_eq!(next_frame(&mut buf, MAX), Ok(None));
    buf.extend_from_slice(b":3}\n");
    assert_eq!(next_frame(&mut buf, MAX), Ok(Some((Framing::Lines, b"{\"c\":3}".to_vec()))));
    assert!(buf.is_empty());
}

#[test]
fn content_length_framing_reads_exactly_the_body() {
    let mut buf = b"Content-Length: 7\r\nContent-Type: application/json\r\n\r\n{\"a\":1}content-length: 2\r\n\r\n{}".to_vec();
    assert_eq!(next_frame(&mut buf, MAX), Ok(Some((Framing::ContentLength, b"{\"a\":1}".to_vec()))));
    assert_eq!(next_frame(&mut buf, MAX), Ok(Some((Framing::ContentLength, b"{}".to_vec()))));
    let mut partial = b"Content-Len".to_vec();
    assert_eq!(next_frame(&mut partial, MAX), Ok(None), "a header prefix waits for more");
    let mut short = b"Content-Length: 10\r\n\r\n{}".to_vec();
    assert_eq!(next_frame(&mut short, MAX), Ok(None), "the body is not complete yet");
}

#[test]
fn oversized_or_broken_frames_are_errors() {
    let mut big = vec![b'x'; MAX + 1];
    assert_eq!(next_frame(&mut big, MAX), Err(FrameError::TooLarge));
    let mut huge = b"Content-Length: 99999\r\n\r\n".to_vec();
    assert_eq!(next_frame(&mut huge, MAX), Err(FrameError::TooLarge));
    let mut bad = b"Content-Length: many\r\n\r\n{}".to_vec();
    assert!(matches!(next_frame(&mut bad, MAX), Err(FrameError::BadHeader(_))));
}

#[test]
fn replies_use_the_framing_of_the_request() {
    assert_eq!(encode(Framing::Lines, b"{}"), b"{}\n".to_vec());
    assert_eq!(encode(Framing::ContentLength, b"{}"), b"Content-Length: 2\r\n\r\n{}".to_vec());
}

async fn listener() -> (u16, tokio::sync::watch::Sender<bool>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("binds");
    let port = listener.local_addr().expect("an address").port();
    let (stop, stopped) = tokio::sync::watch::channel(false);
    tokio::spawn(super::serve(listener, dispatcher(), Arc::from(TOKEN), stopped));
    (port, stop)
}

#[tokio::test]
async fn a_tcp_client_authenticates_then_calls_over_ndjson() {
    let (port, _stop) = listener().await;
    let stream = tokio::net::TcpStream::connect(("127.0.0.1", port)).await.expect("connects");
    let (read, mut write) = stream.into_split();
    let mut lines = BufReader::new(read).lines();
    write.write_all(b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"app.version\"}\n").await.expect("writes");
    let denied: Value = serde_json::from_str(&lines.next_line().await.expect("reads").expect("a line")).expect("json");
    assert_eq!(denied["error"]["code"], -32001);
    write.write_all(format!("{{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"auth\",\"params\":{{\"token\":\"{TOKEN}\"}}}}\n").as_bytes()).await.expect("writes");
    let ok: Value = serde_json::from_str(&lines.next_line().await.expect("reads").expect("a line")).expect("json");
    assert_eq!(ok["result"]["ok"], true);
    write.write_all(b"[{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"app.version\"},{\"jsonrpc\":\"2.0\",\"id\":4,\"method\":\"ui.tree\"}]\n").await.expect("writes");
    let batch: Value = serde_json::from_str(&lines.next_line().await.expect("reads").expect("a line")).expect("json");
    assert_eq!(batch.as_array().map(Vec::len), Some(2));
}

#[tokio::test]
async fn a_tcp_client_may_use_content_length_framing() {
    let (port, _stop) = listener().await;
    let mut stream = tokio::net::TcpStream::connect(("127.0.0.1", port)).await.expect("connects");
    let auth = format!("{{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"auth\",\"params\":[\"{TOKEN}\"]}}");
    stream.write_all(format!("Content-Length: {}\r\n\r\n{auth}", auth.len()).as_bytes()).await.expect("writes");
    let mut reply = vec![0u8; 512];
    let n = stream.read(&mut reply).await.expect("reads");
    let text = String::from_utf8_lossy(&reply[..n]).to_string();
    assert!(text.starts_with("Content-Length: "), "{text}");
    let body = text.split("\r\n\r\n").nth(1).expect("a body");
    assert_eq!(serde_json::from_str::<Value>(body).expect("json")["result"]["ok"], true);
}
