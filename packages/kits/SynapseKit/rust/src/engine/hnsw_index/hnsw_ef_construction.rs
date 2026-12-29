//! `HNSW_EF_CONSTRUCTION`: the HNSW beam width during construction.

/// Beam width during index construction. Higher = better graph quality, slower build.
/// efConstruction=100 is the paper's default for M=16.
pub const HNSW_EF_CONSTRUCTION: usize = 100;
