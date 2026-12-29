//! `HNSW_M`: the HNSW max connections per node per layer.

/// Max connections per node per layer (layers 1+). Layer 0 uses `HNSW_M0 = 2 × M`.
/// M=16 is optimal for high-dimensional embedding spaces (Malkov & Yashunin 2018 §4.1).
pub const HNSW_M: usize = 16;
