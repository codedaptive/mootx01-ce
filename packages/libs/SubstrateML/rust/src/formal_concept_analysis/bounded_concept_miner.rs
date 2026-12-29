//! `BoundedConceptMiner`: bounded concept mining settings.

use super::SeedMode;

/// Bounded concept mining over a materialized `FormalContext`.
///
/// "Bounded" is the contract, not a tuning detail: the miner seeds
/// only from frequent single attributes (support ≥ `min_support`),
/// takes ONE closure per seed, deduplicates by intent, and truncates
/// to `max_concepts` — it never enumerates the full concept lattice.
/// Cost is O(|attributes| × closure), closure being plain bitset
/// intersections — polynomial, no exponential path.
///
/// With `seed_mode: SeedMode::Multi`, a second pass seeds from
/// frequent 2-attribute pairs (both attributes at or above
/// `min_support` individually). This discovers concepts whose minimal
/// generator is a pair rather than a singleton. Cost for the extra
/// pass is O(|frequent|² × closure), bounded by `max_seeds` pairs.
///
/// Set `stability_budget > 0` to compute sampled Kuznetsov stability
/// on every emitted concept via `StabilityEstimator`. The default
/// `stability_budget = 0` keeps stability `None`.
///
/// Deterministic by construction: seeds are visited in the context's
/// sorted attribute order, and the result ordering is fully
/// specified (support desc, then intent size asc, then lexicographic
/// intent), so equal inputs yield identical output across runs.
pub struct BoundedConceptMiner {
    /// Minimum extent size for a seed attribute and for an emitted
    /// concept. `0` is clamped to 1 (an empty-extent concept is
    /// never emitted).
    pub min_support: usize,
    /// Maximum intent size of an emitted concept; closures larger
    /// than this are skipped.
    pub max_intent_size: usize,
    /// Maximum number of concepts returned (post-sort truncation).
    pub max_concepts: usize,
    /// Whether to seed from frequent 2-attribute pairs in addition
    /// to single attributes. Default is `Single`.
    pub seed_mode: SeedMode,
    /// Maximum number of 2-attribute pairs to try in the multi-seed
    /// pass. Caps computational cost; `usize::MAX` is unlimited.
    /// Ignored when `seed_mode == Single`.
    pub max_seeds: usize,
    /// Number of Bernoulli trials per concept for the sampled
    /// Kuznetsov stability estimator. `0` (default) skips estimation
    /// and leaves `stability` as `None` on every emitted concept.
    pub stability_budget: usize,
    /// Seed for the stability PRNG. XOR'd with FNV-1a-64 of each
    /// concept's canonical key to produce an independent per-concept
    /// stream. Default is the canonical conformance seed
    /// `0xCAFEBABEDEADBEEF`. Ignored when `stability_budget == 0`.
    pub stability_seed: u64,
}
