//! fnv1a64_fold: folds bytes into an FNV-1a 64 hash state.

use super::FNV1A64_PRIME;

/// Fold `bytes` into an FNV-1a 64 hash state.
pub fn fnv1a64_fold(bytes: &[u8], mut hash: u64) -> u64 {
    for &b in bytes {
        hash = (hash ^ u64::from(b)).wrapping_mul(FNV1A64_PRIME);
    }
    hash
}
