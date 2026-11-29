//! The bearer token: 256 random bits from the operating system as 64 hex digits, compared in
//! constant time.

use chacha20poly1305::aead::Generate;

/// Bytes of randomness in a generated token.
pub const TOKEN_BYTES: usize = 32;
/// Shortest token accepted from `SIMULACRA_DEV_API_TOKEN`.
pub const MIN_TOKEN_LEN: usize = 16;

/// A fresh token from the operating system's generator.
pub fn generate() -> String {
    let bytes: [u8; TOKEN_BYTES] = Generate::generate();
    hex(&bytes)
}

/// Lower-case hex of `bytes`.
pub fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(DIGITS[(byte >> 4) as usize] as char);
        out.push(DIGITS[(byte & 0x0f) as usize] as char);
    }
    out
}

/// Whether `given` equals `expected`, in time that depends only on their lengths.
pub fn matches(expected: &str, given: &str) -> bool {
    let (a, b) = (expected.as_bytes(), given.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// The token of an `Authorization: Bearer <token>` header value.
pub fn from_bearer(header: &str) -> Option<&str> {
    let (scheme, token) = header.trim().split_once(' ')?;
    scheme.eq_ignore_ascii_case("bearer").then(|| token.trim())
}

/// Whether a token from the environment is long enough to keep.
pub fn acceptable(token: &str) -> bool {
    token.len() >= MIN_TOKEN_LEN && token.chars().all(|c| c.is_ascii_graphic())
}
