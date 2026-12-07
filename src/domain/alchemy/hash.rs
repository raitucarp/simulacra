//! A small stable hash (64-bit FNV-1a): the same input hashes the same in every run, so an
//! agent's cached answer, keyed by its input's hash, survives a restart.

const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const PRIME: u64 = 0x0000_0100_0000_01b3;
/// Separates fields so `("ab", "c")` and `("a", "bc")` differ.
const FIELD_END: u8 = 0xff;

/// A running FNV-1a hash.
#[derive(Debug, Clone, Copy)]
pub struct StableHash(u64);

impl Default for StableHash {
    fn default() -> Self {
        Self(OFFSET)
    }
}

impl StableHash {
    pub fn bytes(&mut self, bytes: &[u8]) -> &mut Self {
        for byte in bytes.iter().chain(std::iter::once(&FIELD_END)) {
            self.0 ^= u64::from(*byte);
            self.0 = self.0.wrapping_mul(PRIME);
        }
        self
    }

    pub fn str(&mut self, text: &str) -> &mut Self {
        self.bytes(text.as_bytes())
    }

    pub fn u64(&mut self, value: u64) -> &mut Self {
        self.bytes(&value.to_le_bytes())
    }

    pub fn f64(&mut self, value: f64) -> &mut Self {
        self.u64(value.to_bits())
    }

    pub fn finish(&self) -> u64 {
        self.0
    }
}

/// The hash as the fixed-width hex key a graph's answer cache stores.
pub fn hex(hash: u64) -> String {
    format!("{hash:016x}")
}
