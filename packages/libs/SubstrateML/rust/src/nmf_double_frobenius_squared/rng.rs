// nmf_double_frobenius_squared/rng.rs
//
// `Rng`.

// MARK: - Deterministic RNG

/// SplitMix64 seeded PRNG for `NMFDoubleFrobeniusSquared`.
///
/// Uses the standard SplitMix64 constants (same as
/// `RandomWalks::SplitMix64`), but the output transformation is different:
/// top-53-bit draw scaled to [0,1), then floored to 1e-3.
pub(super) struct Rng {
    pub(super) state: u64,
}
