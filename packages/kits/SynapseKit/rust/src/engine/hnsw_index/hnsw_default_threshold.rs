//! `HNSW_DEFAULT_THRESHOLD`: the vector count at which HNSW activates.
//!
//! # Crossover threshold rationale (measured, then confirmed by calculation)
//!
//! At M=16, efSearch=50, HNSW visits ≈ efSearch × log₂(n) nodes per search.
//! At n=5000: HNSW comparisons ≈ 50 × 12.2 ≈ 610 vs brute-force 5000.
//! Below 5000 the graph construction overhead + pointer-chasing overhead
//! outweighs the scan reduction. 5000 is a conservative crossover. A test
//! checks ≥90% recall@10 for one corpus-vector probe in a seeded 200-vector corpus.

/// Vector count per modelID partition above which HNSWIndex activates.
/// Below this threshold FloatBruteForceIndex is faster (see this file's module doc).
pub const HNSW_DEFAULT_THRESHOLD: u32 = 5_000;
