//! Message framing on the TCP port, detected per message: newline-delimited JSON, or LSP-style
//! `Content-Length:` headers followed by the body. A reply uses the framing of its request.

/// How a message was framed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Framing {
    /// One JSON value per line.
    Lines,
    /// `Content-Length: <n>\r\n\r\n<n bytes>`.
    ContentLength,
}

/// A framing error; the connection is closed after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrameError {
    TooLarge,
    BadHeader(String),
}

const HEADER: &[u8] = b"content-length";
/// Longest header block accepted.
const MAX_HEADER_BYTES: usize = 4096;

/// Takes the next complete message out of `buf`; `Ok(None)` until one is complete.
pub fn next_frame(buf: &mut Vec<u8>, max: usize) -> Result<Option<(Framing, Vec<u8>)>, FrameError> {
    let start = buf.iter().position(|b| !b.is_ascii_whitespace()).unwrap_or(buf.len());
    buf.drain(..start);
    if buf.is_empty() {
        return Ok(None);
    }
    let probe = buf.len().min(HEADER.len());
    if buf[..probe].eq_ignore_ascii_case(&HEADER[..probe]) {
        return if probe < HEADER.len() { Ok(None) } else { header_frame(buf, max) };
    }
    match buf.iter().position(|b| *b == b'\n') {
        Some(end) => {
            let mut line: Vec<u8> = buf.drain(..=end).collect();
            while line.last().is_some_and(|b| b.is_ascii_whitespace()) {
                line.pop();
            }
            Ok(Some((Framing::Lines, line)))
        }
        None if buf.len() > max => Err(FrameError::TooLarge),
        None => Ok(None),
    }
}

/// A `Content-Length` framed message, once its headers and body are in.
fn header_frame(buf: &mut Vec<u8>, max: usize) -> Result<Option<(Framing, Vec<u8>)>, FrameError> {
    let Some((head_end, body_start)) = header_end(buf) else {
        return if buf.len() > MAX_HEADER_BYTES { Err(FrameError::BadHeader("headers never end".into())) } else { Ok(None) };
    };
    let head = String::from_utf8_lossy(&buf[..head_end]).to_string();
    let length = head
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(name, _)| name.trim().eq_ignore_ascii_case("content-length"))
        .and_then(|(_, value)| value.trim().parse::<usize>().ok())
        .ok_or_else(|| FrameError::BadHeader(format!("no valid Content-Length in {head:?}")))?;
    if length > max {
        return Err(FrameError::TooLarge);
    }
    if buf.len() < body_start + length {
        return Ok(None);
    }
    let body = buf[body_start..body_start + length].to_vec();
    buf.drain(..body_start + length);
    Ok(Some((Framing::ContentLength, body)))
}

/// Where the header block ends and the body starts (`\r\n\r\n`, or `\n\n`).
fn header_end(buf: &[u8]) -> Option<(usize, usize)> {
    let crlf = buf.windows(4).position(|w| w == b"\r\n\r\n").map(|at| (at, at + 4));
    let lf = buf.windows(2).position(|w| w == b"\n\n").map(|at| (at, at + 2));
    match (crlf, lf) {
        (Some(a), Some(b)) => Some(if a.0 <= b.0 { a } else { b }),
        (a, b) => a.or(b),
    }
}

/// `body` framed as `framing`.
pub fn encode(framing: Framing, body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(body.len() + 32);
    if framing == Framing::ContentLength {
        out.extend_from_slice(format!("Content-Length: {}\r\n\r\n", body.len()).as_bytes());
        out.extend_from_slice(body);
    } else {
        out.extend_from_slice(body);
        out.push(b'\n');
    }
    out
}
