//! `HNSW_MAX_PERSISTED_LAYER`: the cap on a persisted graph row's layer.

/// Upper bound accepted for a persisted `hnsw_graph.layer` value. Persisted
/// graph rows are UNTRUSTED input; `layer` sizes the
/// per-node neighbour-layer allocation, so it must be capped consistently
/// with the index's own level generation: `assign_level` draws
/// `floor(-ln(u) × mL)` with mL = 1/ln(16) ≈ 0.3607, so
/// P(level ≥ 32) = exp(-32/mL) ≈ 3e-39 — an honest graph can never persist
/// a layer this high. Any row above the cap is structurally invalid.
pub const HNSW_MAX_PERSISTED_LAYER: usize = 32;
