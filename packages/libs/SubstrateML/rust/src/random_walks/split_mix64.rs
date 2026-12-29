// random_walks/split_mix64.rs
//
// `SplitMix64`.

// SplitMix64 (matching the harness deterministic PRNG)
pub struct SplitMix64 {
    pub state: u64,
}
