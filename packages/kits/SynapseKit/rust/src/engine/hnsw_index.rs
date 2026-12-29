// Over 150 lines: the module doc (62 lines) and the HNSWIndex struct with its field docs (66 lines), kept here so every child impl reads its private fields.
//! HNSWIndex: approximate nearest-neighbour index.
//!
//! Hierarchical Navigable Small World approximate nearest-neighbour index
//! for the float32 lane.
//!
//! # Architecture
//!
//! The graph is a layered navigable small-world structure. Every vector is a
//! node; each node keeps a short neighbour list per layer. The top layer is
//! sparse with long hops, the bottom layer (0) holds every node. A search
//! enters at the top, greedily hops toward the query, drops one layer, and
//! repeats until it reaches layer 0, where it collects `efSearch` candidates.
//! Cost grows logarithmically in corpus size; brute-force grows linearly.
//!
//! # Design decisions
//!
//! - Float lane ONLY. The binary lane is untouched; it is already exact.
//! - Cross-port determinism NOT required. Any valid HNSW graph answers
//!   correctly; graph shapes may differ between implementations.
//! - Within-port reproducibility IS required. SplitMix64 seeded at index
//!   creation so the same seed + insertion order yields the same graph.
//! - CROSS-RUN identity for BULK builds (SPEC B-13b): every bulk rebuild
//!   (`compact()` here; `VectorStore::rebuild_hnsw_index` at the store)
//!   inserts rows in content-stable order — fnv1a64(payload bytes) ASC, then
//!   item_id ASC in `compact()` or the full key ASC at the store — so
//!   identical content yields an identical graph across
//!   independent builds even though item UUIDs differ per provisioning.
//!   Incremental single-row inserts keep ARRIVAL order: only bulk rebuilds
//!   guarantee cross-run identity; the next bulk rebuild (a retrain's
//!   post-publish rebuild, a shadow swap) or BETA `compact()` converges an
//!   incrementally-grown graph.
//! - PARALLEL bulk build: every bulk rebuild goes through `build_bulk`, which
//!   links rows in fixed batches with the neighbour searches on worker
//!   threads and every graph write in a fixed sequential order. The graph is
//!   identical across runs and thread counts; `tests/hnsw_build_tests/`
//!   pins a golden digest of it.
//! - Stored norms: each node's norm is computed once at node creation and
//!   every distance call reuses it (bit-identical to recomputing it).
//! - Crossover threshold: 5,000 vectors per modelID partition. Below this
//!   count `FloatBruteForceIndex` is faster (the rationale is the module doc
//!   of `hnsw_index/hnsw_default_threshold.rs`).
//! - Nearest only. Farthest queries still use `FloatBruteForceIndex` regardless
//!   of corpus size — anti-similarity with HNSW requires a full-graph scan
//!   and provides no speed benefit.
//!
//! # Default parameters (Malkov & Yashunin 2018)
//!
//! - M              = 16   (max connections per layer; 2×M at layer 0)
//! - efConstruction = 100  (beam width during insert)
//! - efSearch       = 50   (beam width during search)
//! - seed           = 42   (SplitMix64 initial state; overridable in tests)
//!
//! # Float determinism
//!
//! THIS LANE IS NOT FOUR-WAY BIT-IDENTICAL.
//! Graph layout depends on pointer order and float rounding, so cross-port
//! bit-identity is not guaranteed.
//!
//! # Shared engine types
//!
//! This file does NOT modify any shared engine type. If a new field is needed
//! on a shared type, that is a change to the shared types with a spec update,
//! not a local addition.

use crate::error::SynapseKitError;
use crate::vector_store::VectorMatch;

mod build_bulk;
mod construction;
mod counts;
mod default_build_threads;
mod graph_row;
mod graph_rows;
mod hnsw_build_batch;
mod hnsw_default_threshold;
mod hnsw_ef_construction;
mod hnsw_ef_search;
mod hnsw_m;
mod hnsw_m0;
mod hnsw_max_persisted_layer;
mod hnsw_ml;
mod holds_live_vector;
mod insert;
mod layer_cap;
mod level_assignment;
mod link_batch;
mod load_from_graph_rows;
mod maintenance;
mod node;
mod node_distance;
mod norms;
mod parallel_map;
mod plan_batch_row;
mod search;
mod search_layer;
#[cfg(test)]
mod tests;

pub use default_build_threads::default_build_threads;
pub use graph_row::GraphRow;
pub use hnsw_build_batch::HNSW_BUILD_BATCH;
pub use hnsw_default_threshold::HNSW_DEFAULT_THRESHOLD;
pub use hnsw_ef_construction::HNSW_EF_CONSTRUCTION;
pub use hnsw_ef_search::HNSW_EF_SEARCH;
pub use hnsw_m::HNSW_M;
pub use hnsw_m0::HNSW_M0;
pub use hnsw_max_persisted_layer::HNSW_MAX_PERSISTED_LAYER;
use hnsw_ml::HNSW_ML;
use layer_cap::layer_cap;
use node::Node;
use norms::{vector_norm, NO_VECTOR_NORM};
use parallel_map::parallel_map;

// MARK: - HNSWIndex

/// Approximate nearest-neighbour index for the float32 dense lane.
///
/// Implements HNSW (Malkov & Yashunin 2018) over resident float32 vectors.
/// Owns both the graph structure (neighbour lists) and the flat vector bytes
/// (for distance computation without a separate store lookup). At/above the
/// crossover threshold `VectorStore` routes nearest-float queries here; below
/// the threshold `FloatBruteForceIndex` is the active index.
///
/// This is an APPROXIMATE index. `FloatBruteForceIndex` is the conformance oracle.
/// A test checks ≥90% overlap with the oracle's top 10 for one corpus-vector
/// probe in a seeded 200-vector corpus.
///
/// Thread-safety: this struct is NOT thread-safe by itself. VectorStore wraps it
/// inside the `Mutex<HotState>` lock — all access is serialised by the caller.
///
/// # No Default impl
///
/// Use `HNSWIndex::new(seed)` or `HNSWIndex::new_default()`. No `impl Default`
/// is provided by design: `new()` and `new_default()` are the only constructors.
pub struct HNSWIndex {
    /// All nodes in insertion order. A node's array index is its graph node_id.
    nodes: Vec<Node>,

    /// item_id → node array index. O(1) lookup by item_id.
    node_index: std::collections::HashMap<String, i32>,

    /// Current graph entry point (top-layer seed for search). None when empty.
    entry_point: Option<i32>,

    /// Highest layer currently in use (0 = all nodes at layer 0 only).
    max_layer: usize,

    /// SplitMix64 state. Seeded at init; same seed + insertion order → same graph.
    rng_state: u64,

    /// Byte count per vector (float32 stride = dim × 4). None before first insert.
    vector_stride: Option<usize>,

    /// Every node's float32 vector, flat: node `i` owns
    /// `vectors[i * dim .. (i + 1) * dim]`. One contiguous array instead of a
    /// byte buffer per node, so a distance call reads floats directly with no
    /// per-element LE decode.
    vectors: Vec<f32>,

    /// Every node's Euclidean norm, `norms[i]` for node `i`, computed ONCE when
    /// the node is created (`vector_norm`). The cosine distance divides by the
    /// product of the two norms; storing the node's side removes a full
    /// sum-of-squares pass from every distance call. `NO_VECTOR_NORM` marks a
    /// node with no usable vector (see that constant).
    norms: Vec<f32>,

    /// Shadow-swap generation identity. Fixed at build or load time.
    ///
    /// Set to the store's serving generation when a store rebuild attempt
    /// (`VectorStore::rebuild_hnsw_index_attempt`, run once by
    /// `rebuild_hnsw_index` and up to three times by a swap) builds the graph
    /// (stamped BEFORE persisting so a crash
    /// between stamp and persist leaves an absent graph, not a mismatched one).
    /// Set to `expected_generation` when loaded via `load_from_graph_rows`.
    ///
    /// `find_nearest_float` checks this value against the current serving
    /// generation before routing a query here. A mismatch means the graph is
    /// stale (crash between flip-commit and rebuild) and the query falls back
    /// to exact scan. A new graph starts at generation 0.
    generation: i64,
}
