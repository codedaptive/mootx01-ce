use substrate_ml::random_walks::SplitMix64;
use substrate_types::fnv;

use super::{RI_DIMENSION, RI_NONZEROS};

/// Generate the sparse ternary index vector for a single term.
///
/// The index vector is deterministic: identical output for the same term
/// across all runs, all processes, and both language ports.
///
/// Algorithm:
///   1. seed = fnv::hash64(term.to_lowercase())
///   2. rng  = SplitMix64::new(seed)
///   3. for i in 0..K: pos = rng.next() % D, sign = if (rng.next() & 1) == 1 { +1 } else { -1 }
///      Write (pos, sign) into the D-dimensional float vector.
///      Collision: last sign wins (no rejection loop, call count stays 2*K).
///
/// The 2K draw sequence is fixed and MUST be identical in the Swift port.
pub fn ri_index_vector(term: &str) -> Vec<f32> {
    ri_index_vector_with_dimensions(term, RI_DIMENSION)
}

pub(super) fn ri_index_vector_with_dimensions(term: &str, dimensions: usize) -> Vec<f32> {
    let seed = fnv::hash64(&term.to_lowercase());
    let mut rng = SplitMix64::new(seed);
    let mut vec = vec![0.0f32; dimensions];
    for _ in 0..RI_NONZEROS {
        let pos = (rng.next() % dimensions as u64) as usize;
        // Draw 2: sign. Low bit of PRNG output.
        let sign: f32 = if (rng.next() & 1) == 1 { 1.0 } else { -1.0 };
        // Collision: last sign wins. No rejection loop needed; 2*K draws total.
        vec[pos] = sign;
    }
    vec
}
