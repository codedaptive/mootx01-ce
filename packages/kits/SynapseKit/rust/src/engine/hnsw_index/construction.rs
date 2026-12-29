//! `HNSWIndex`: construction and the shadow-swap generation.

use super::*;

impl HNSWIndex {
    /// Construct an empty HNSW index with a given SplitMix64 seed.
    ///
    /// Use `new_default()` for the production seed (42). The seed parameter
    /// exists for tests that need to explore different graph shapes with the same
    /// data set.
    ///
    /// - Parameter seed: SplitMix64 initial state. Default production value is 42.
    pub fn new(seed: u64) -> Self {
        HNSWIndex {
            nodes: Vec::new(),
            node_index: std::collections::HashMap::new(),
            entry_point: None,
            max_layer: 0,
            rng_state: seed,
            vector_stride: None,
            vectors: Vec::new(),
            norms: Vec::new(),
            // New graphs start at generation 0. A store rebuild attempt
            // (VectorStore::rebuild_hnsw_index_attempt) calls
            // set_generation(serving_gen) before persisting.
            generation: 0,
        }
    }

    /// Construct an empty HNSW index with the production seed (42).
    ///
    /// The canonical entry point for all non-test callers.
    pub fn new_default() -> Self {
        Self::new(42)
    }

    /// The shadow-swap generation this index was built for or loaded from.
    ///
    /// `find_nearest_float` compares this against the store's current serving
    /// generation before routing a query here. A mismatch means the graph is
    /// stale (crash between flip-commit and rebuild) and the query falls back
    /// to exact scan.
    pub fn generation(&self) -> i64 {
        self.generation
    }

    /// Stamp this graph with the given generation.
    ///
    /// Called by a store rebuild attempt
    /// (`VectorStore::rebuild_hnsw_index_attempt`, behind `rebuild_hnsw_index`
    /// and each attempt of a swap) AFTER building the graph and BEFORE
    /// persisting it. The stamp ensures that if the process
    /// crashes between persist and the serving-generation registry flip, the
    /// next open sees a generation-0 graph for a non-0 serving generation and
    /// correctly treats it as absent, falling back to exact scan.
    pub fn set_generation(&mut self, gen: i64) {
        self.generation = gen;
    }
}
