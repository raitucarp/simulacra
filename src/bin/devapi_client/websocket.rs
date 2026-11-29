//! A small WebSocket client (RFC 6455) for text messages: the opening handshake, masked
//! client frames, fragmented server messages, ping / pong and close. Enough for the developer
//! API's JSON-RPC endpoint, without a WebSocket dependency.

use simulacra::devapi::client::Result;
use base64::Engine;
use chacha20poly1305::aead::Generate;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

const TEXT: u8 = 0x1;
const BINARY: u8 = 0x2;
const CLOSE: u8 = 0x8;
const PING: u8 = 0x9;
const PONG: u8 = 0xA;
const FIN: u8 = 0x80;
const MASKED: u8 = 0x80;

/// An open WebSocket.
pub struct WebSocket {
    stream: TcpStream,
    buf: Vec<u8>,
}

impl WebSocket {
    /// Opens `ws://<authority><path>`.
    pub async fn connect(authority: &str, path: &str) -> Result<Self> {
        let mut stream = TcpStream::connect(authority).await?;
        let nonce: [u8; 16] = Generate::generate();
        let key = base64::engine::general_purpose::STANDARD.encode(nonce);
        let request = format!("GET {path} HTTP/1.1\r\nHost: {authority}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n\r\n");
        stream.write_all(request.as_bytes()).await?;
        let mut buf = Vec::new();
        let end = loop {
            if let Some(at) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                break at + 4;
            }
            let mut chunk = [0u8; 4096];
            let n = stream.read(&mut chunk).await?;
            if n == 0 {
                return Err("the server closed during the handshake".into());
            }
            buf.extend_from_slice(&chunk[..n]);
        };
        let head = String::from_utf8_lossy(&buf[..end]).to_string();
        if !head.starts_with("HTTP/1.1 101") {
            return Err(format!("WebSocket upgrade refused: {}", head.lines().next().unwrap_or_default()).into());
        }
        buf.drain(..end);
        Ok(Self { stream, buf })
    }

    /// Sends one text message.
    pub async fn send_text(&mut self, text: &str) -> Result<()> {
        self.send_frame(TEXT, text.as_bytes()).await
    }

    async fn send_frame(&mut self, opcode: u8, payload: &[u8]) -> Result<()> {
        let mask: [u8; 4] = Generate::generate();
        let mut frame = vec![FIN | opcode];
        match payload.len() {
            n if n < 126 => frame.push(MASKED | n as u8),
            n if n <= usize::from(u16::MAX) => {
                frame.push(MASKED | 126);
                frame.extend_from_slice(&(n as u16).to_be_bytes());
            }
            n => {
                frame.push(MASKED | 127);
                frame.extend_from_slice(&(n as u64).to_be_bytes());
            }
        }
        frame.extend_from_slice(&mask);
        frame.extend(payload.iter().enumerate().map(|(i, byte)| byte ^ mask[i % 4]));
        self.stream.write_all(&frame).await?;
        Ok(())
    }

    /// The next text (or binary) message; pings are answered on the way.
    pub async fn receive_text(&mut self) -> Result<String> {
        let mut message = Vec::new();
        loop {
            let (fin, opcode, payload) = self.read_frame().await?;
            match opcode {
                PING => self.send_frame(PONG, &payload).await?,
                PONG => {}
                CLOSE => return Err("the server closed the WebSocket".into()),
                _ => {
                    message.extend_from_slice(&payload);
                    if fin && (opcode == TEXT || opcode == BINARY || opcode == 0) {
                        return Ok(String::from_utf8_lossy(&message).to_string());
                    }
                }
            }
        }
    }

    async fn read_frame(&mut self) -> Result<(bool, u8, Vec<u8>)> {
        self.fill(2).await?;
        let (first, second) = (self.buf[0], self.buf[1]);
        let (mut header, mut length) = (2usize, u64::from(second & 0x7f));
        if length == 126 {
            self.fill(4).await?;
            length = u64::from(u16::from_be_bytes([self.buf[2], self.buf[3]]));
            header = 4;
        } else if length == 127 {
            self.fill(10).await?;
            length = u64::from_be_bytes(self.buf[2..10].try_into().unwrap_or([0; 8]));
            header = 10;
        }
        let total = header + usize::try_from(length)?;
        self.fill(total).await?;
        let payload = self.buf[header..total].to_vec();
        self.buf.drain(..total);
        Ok((first & FIN != 0, first & 0x0f, payload))
    }

    /// Reads until at least `n` bytes are buffered.
    async fn fill(&mut self, n: usize) -> Result<()> {
        while self.buf.len() < n {
            let mut chunk = vec![0u8; 64 * 1024];
            let read = self.stream.read(&mut chunk).await?;
            if read == 0 {
                return Err("the WebSocket closed".into());
            }
            self.buf.extend_from_slice(&chunk[..read]);
        }
        Ok(())
    }
}
