//! [`input_hash`]: the key an AI stage's answer is cached under. FNV-1a, so it is the same on
//! every machine and in every version (std's hasher promises neither).

use super::params::Params;

const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const PRIME: u64 = 0x0000_0100_0000_01b3;

/// FNV-1a of `bytes`, continuing from `state`.
pub(crate) fn fnv(state: u64, bytes: &[u8]) -> u64 {
    bytes.iter().fold(state, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(PRIME))
}

/// FNV-1a of `bytes` from the standard offset.
pub(crate) fn fnv1a(bytes: &[u8]) -> u64 {
    fnv(OFFSET, bytes)
}

/// The cache key of running operator `op` with `params` on `text`: 16 hex digits.
pub fn input_hash(op: &str, params: &Params, text: &str) -> String {
    let state = [op.as_bytes(), params.canonical().as_bytes(), text.as_bytes()].iter().fold(OFFSET, |state, part| fnv(fnv(state, part), &[0]));
    format!("{state:016x}")
}
