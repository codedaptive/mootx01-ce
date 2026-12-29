//! `HNSW_ML`: the HNSW level multiplier.

/// Level multiplier for probabilistic level assignment: 1/ln(M).
/// Controls the expected number of layers; smaller mL = fewer, denser layers.
/// Precomputed: 1/ln(16) = 1/(4×ln(2)) ≈ 0.36067376022224085.
/// Cannot be computed via `f64::ln()` in a const context (not a const fn in stable Rust).
pub(super) const HNSW_ML: f64 = 0.36067376022224085_f64;
