//! `StabilityEstimator`: the sampled Kuznetsov stability estimator.

// -- StabilityEstimator -------------------------------------------

/// Sampled Kuznetsov stability estimator for a `FormalConcept`.
///
/// Stability measures how "robust" a concept is: what fraction of
/// Bernoulli(p=0.5) subsets of its extent share the same intent.
/// Exact computation is exponential (enumerate all 2^|extent| subsets);
/// this estimator draws `budget` independent Bernoulli samples and
/// returns the hit fraction. Result is in `[0.0, 1.0]`.
///
/// Per-concept RNG isolation: the per-concept seed is
/// `global_seed XOR fnv64(canonical_key(concept))` so each concept
/// gets its own independent PRNG stream regardless of call order.
/// Canonical key format: `"rowID0,rowID1,...|ns:key:val|ns:key:val|..."`
/// (extent indices comma-joined, intent attributes pipe-joined,
/// each attribute as `namespace:key:value`).
pub struct StabilityEstimator;
