//! `HNSW_M0`: the HNSW max connections at layer 0.

use super::HNSW_M;

/// Max connections at layer 0. Always 2 × M (per-paper recommendation).
pub const HNSW_M0: usize = HNSW_M * 2;
