//! Inherent impl of `StabilityEstimator`: `estimate` and its canonical key.

use crate::random_walks::SplitMix64;
use substrate_types::fnv;

use super::{FormalConcept, FormalContext, RowId, StabilityEstimator};

impl StabilityEstimator {
    /// Estimates sampled Kuznetsov stability for `concept` in `context`.
    ///
    /// Returns `0.0` immediately when `budget == 0` or the extent is
    /// empty. Otherwise runs `budget` Bernoulli trials using SplitMix64
    /// seeded with `seed XOR fnv64(canonical_key(concept))`.
    pub fn estimate(
        concept: &FormalConcept,
        context: &FormalContext,
        budget: usize,
        seed: u64,
    ) -> f64 {
        if budget == 0 || concept.extent.is_empty() {
            return 0.0;
        }
        let per_concept_seed = seed ^ fnv::hash64(&Self::canonical_key(concept));
        let mut rng = SplitMix64::new(per_concept_seed);
        let mut hits: usize = 0;
        for _ in 0..budget {
            let subset: Vec<RowId> = concept
                .extent
                .iter()
                .filter(|_| rng.next() & 1 == 1)
                .copied()
                .collect();
            if context.intent(&subset) == concept.intent {
                hits += 1;
            }
        }
        hits as f64 / budget as f64
    }

    /// Canonical key for per-concept seed derivation.
    /// Format: `"row0,row1,...|ns:key:val|ns:key:val|..."`.
    /// Extent indices are comma-joined; intent attributes (already
    /// sorted ascending) are pipe-joined as `namespace:key:value`.
    fn canonical_key(concept: &FormalConcept) -> String {
        let extent_part: Vec<String> =
            concept.extent.iter().map(|r| r.to_string()).collect();
        let intent_part: Vec<String> = concept
            .intent
            .iter()
            .map(|a| format!("{}:{}:{}", a.namespace, a.key, a.value))
            .collect();
        format!("{}|{}", extent_part.join(","), intent_part.join("|"))
    }
}
