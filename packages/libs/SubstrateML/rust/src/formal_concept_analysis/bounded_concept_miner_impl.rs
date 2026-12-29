//! Inherent impl of `BoundedConceptMiner`: the constructors.

use super::{BoundedConceptMiner, SeedMode};

impl BoundedConceptMiner {
    /// Creates a miner with `seed_mode: Single`, no pair-seed cap,
    /// and `stability_budget: 0` (stability is always `None` on emitted concepts).
    pub fn new(min_support: usize, max_intent_size: usize, max_concepts: usize) -> Self {
        BoundedConceptMiner {
            min_support,
            max_intent_size,
            max_concepts,
            seed_mode: SeedMode::Single,
            max_seeds: usize::MAX,
            stability_budget: 0,
            stability_seed: 0xCAFE_BABE_DEAD_BEEF,
        }
    }

    /// Creates a miner with explicit seed mode and max-seeds cap.
    /// `stability_budget` defaults to `0` (no stability estimation).
    pub fn new_with_seed_mode(
        min_support: usize,
        max_intent_size: usize,
        max_concepts: usize,
        seed_mode: SeedMode,
        max_seeds: usize,
    ) -> Self {
        BoundedConceptMiner {
            min_support,
            max_intent_size,
            max_concepts,
            seed_mode,
            max_seeds,
            stability_budget: 0,
            stability_seed: 0xCAFE_BABE_DEAD_BEEF,
        }
    }
}
