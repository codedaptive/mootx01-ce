/// Upper bound accepted for a persisted `hnsw_graph.layer` value. Persisted
/// graph rows are UNTRUSTED input; `layer` sizes the
/// per-node neighbour-layer allocation, so it must be capped consistently
/// with the index's own level generation: `assignLevel` draws
/// `floor(-ln(u) × mL)` with mL = 1/ln(16) ≈ 0.3607, so
/// P(level ≥ 32) = exp(-32/mL) ≈ 3e-39 — an honest graph can never persist
/// a layer this high. Any row above the cap is structurally invalid.
public let hnswMaxPersistedLayer: Int = 32
