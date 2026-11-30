//! Embeddings: a hashed bag of words, so texts that share words are close together.

use super::words::{hash, words};

/// Length of every vector.
pub const DIMENSIONS: usize = 256;

/// The unit vector of `text`.
pub fn embed(text: &str) -> Vec<f64> {
    let mut vector = vec![0.0_f64; DIMENSIONS];
    for word in words(text) {
        let h = hash(&word) as usize;
        vector[h % DIMENSIONS] += 1.0;
        vector[(h >> 8) % DIMENSIONS] += 0.5;
    }
    let norm = vector.iter().map(|x| x * x).sum::<f64>().sqrt();
    let norm = if norm > 0.0 { norm } else { 1.0 };
    vector.iter().map(|x| x / norm).collect()
}
