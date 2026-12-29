//! `HNSWIndex`: the SplitMix64 generator and level assignment.

use super::*;

impl HNSWIndex {
    // MARK: - SplitMix64 RNG

    /// Advance state and return the next pseudorandom u64.
    ///
    /// SplitMix64 (Vigna 2015): one-state, zero-avalanche, good statistical properties.
    fn next_random(&mut self) -> u64 {
        self.rng_state = self.rng_state.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.rng_state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }

    /// Draw a HNSW node level from the geometric distribution.
    ///
    /// Formula: `floor(-ln(u) × mL)` where u ~ Uniform(0,1), mL = 1/ln(M).
    /// Always ≥ 0 (every node appears at layer 0). Approximately 1/M of nodes
    /// appear at layer 1, 1/M² at layer 2, and so on.
    pub(super) fn assign_level(&mut self) -> usize {
        // Map u64 to uniform (0,1) using top 53 bits (IEEE-754 double mantissa).
        let r = self.next_random();
        let u = (r >> 11) as f64 * (1.0 / (1u64 << 53) as f64);
        let level = (-f64::ln(f64::max(u, 1e-15)) * HNSW_ML) as usize;
        level
    }
}
