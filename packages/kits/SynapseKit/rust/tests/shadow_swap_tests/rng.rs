//! The suite's seeded RNG (SplitMix64) and the random engrams and ids drawn from it.

// ── SplitMix64 RNG (local copy — avoids cross-suite seed collisions) ──────────

pub(super) struct SplitMix64SW {
    pub(super) state: u64,
}

impl SplitMix64SW {
    pub(super) fn new(seed: u64) -> Self {
        SplitMix64SW { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }

    pub(super) fn next_f32(&mut self) -> f32 {
        (self.next_u64() >> 11) as f32 * (1.0_f32 / (1u64 << 53) as f32)
    }
}

/// A random engram drawn from `rng`, for the binary lane.
pub(super) fn random_engram(rng: &mut SplitMix64SW) -> engram_lib::Engram {
    engram_lib::Engram::new(rng.next_u64(), rng.next_u64(), rng.next_u64(), rng.next_u64())
}

/// The ids and generations of a result list, for assertion messages.
pub(super) fn id_gens(hits: &[synapsekit::VectorMatch]) -> Vec<(String, i64)> {
    hits.iter().map(|h| (h.item_id.clone(), h.generation)).collect()
}
