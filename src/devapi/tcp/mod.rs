//! The raw TCP listener: JSON-RPC 2.0 with newline or `Content-Length` framing (detected per
//! message). A connection must `auth` with the token before anything else, and may subscribe to
//! events, which arrive as notifications in the framing of its last request.

pub mod framing;

use super::dispatch::Dispatcher;
use super::limits::{MAX_FRAME_BYTES, MAX_TCP_CONNECTIONS};
use super::rpc::Session;
use framing::{encode, next_frame, Framing};
use serde_json::Value;
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, watch, Semaphore};

/// Accepts connections until `shutdown` turns true.
pub async fn serve(listener: TcpListener, dispatcher: Arc<Dispatcher>, token: Arc<str>, mut shutdown: watch::Receiver<bool>) {
    let slots = Arc::new(Semaphore::new(MAX_TCP_CONNECTIONS));
    loop {
        tokio::select! {
            accepted = listener.accept() => {
                let Ok((stream, peer)) = accepted else { continue };
                let Ok(permit) = slots.clone().try_acquire_owned() else { continue };
                if !peer.ip().is_loopback() {
                    continue;
                }
                let (dispatcher, token, shutdown) = (dispatcher.clone(), token.clone(), shutdown.clone());
                tokio::spawn(async move {
                    connection(stream, dispatcher, token, shutdown).await;
                    drop(permit);
                });
            }
            _ = shutdown.changed() => break,
        }
    }
}

/// Serves one connection until it closes, misbehaves or the server stops.
async fn connection(stream: TcpStream, dispatcher: Arc<Dispatcher>, token: Arc<str>, mut shutdown: watch::Receiver<bool>) {
    let (mut reader, mut writer) = stream.into_split();
    let (out, mut outgoing) = mpsc::unbounded_channel::<Vec<u8>>();
    let framing = Arc::new(Mutex::new(Framing::Lines));
    let notify = spawn_notifier(framing.clone(), out.clone());
    tokio::spawn(async move {
        while let Some(bytes) = outgoing.recv().await {
            if writer.write_all(&bytes).await.is_err() {
                break;
            }
        }
    });
    let mut session = Session::new(dispatcher, token, false, Some(notify));
    let mut buf = Vec::new();
    let mut chunk = vec![0u8; 64 * 1024];
    loop {
        let read = tokio::select! {
            read = reader.read(&mut chunk) => read,
            _ = shutdown.changed() => break,
        };
        let Ok(n @ 1..) = read else { break };
        buf.extend_from_slice(&chunk[..n]);
        if !drain_frames(&mut buf, &mut session, &framing, &out).await || session.should_close() {
            break;
        }
    }
}

/// The channel a session's notifications go to: each is framed like the last request.
fn spawn_notifier(framing: Arc<Mutex<Framing>>, out: mpsc::UnboundedSender<Vec<u8>>) -> mpsc::UnboundedSender<Value> {
    let (notify, mut notifications) = mpsc::unbounded_channel::<Value>();
    tokio::spawn(async move {
        while let Some(note) = notifications.recv().await {
            let kind = *framing.lock().unwrap_or_else(|p| p.into_inner());
            if out.send(encode(kind, note.to_string().as_bytes())).is_err() {
                break;
            }
        }
    });
    notify
}

/// Answers every complete message in `buf`; `false` when the connection must close.
async fn drain_frames(buf: &mut Vec<u8>, session: &mut Session, framing: &Mutex<Framing>, out: &mpsc::UnboundedSender<Vec<u8>>) -> bool {
    loop {
        let (kind, body) = match next_frame(buf, MAX_FRAME_BYTES) {
            Ok(Some(frame)) => frame,
            Ok(None) => return true,
            Err(_) => return false,
        };
        *framing.lock().unwrap_or_else(|p| p.into_inner()) = kind;
        let text = String::from_utf8_lossy(&body);
        if let Some(reply) = session.handle_text(&text).await {
            if out.send(encode(kind, reply.to_string().as_bytes())).is_err() {
                return false;
            }
        }
        if session.should_close() {
            return false;
        }
    }
}

#[cfg(test)]
mod tests;
