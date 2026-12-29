// HNSWIndex.swift
//
// Hierarchical Navigable Small World approximate nearest-neighbour index
// for the float lane.
//
// Architecture:
//   The graph is a layered navigable small-world structure. Every vector is a
//   node; each node keeps a short neighbour list per layer. The top layer is
//   sparse with long hops, the bottom layer (0) holds every node. A search
//   enters at the top, greedily hops toward the query, drops one layer, and
//   repeats until it reaches layer 0, where it collects efSearch candidates.
//   Cost grows logarithmically in corpus size; brute-force grows linearly.
//
// Design decisions:
//   - Float lane ONLY. The binary lane is untouched; it is already exact.
//   - Cross-port determinism NOT required. Any valid HNSW graph answers
//     correctly.
//   - Within-port reproducibility IS required. SplitMix64 seeded at index
//     creation so the same seed + insertion order yields the same graph.
//   - CROSS-RUN identity for BULK builds (SPEC B-13b): every bulk rebuild
//     (compact() here; VectorStore.rebuildHNSWIndex at the store) inserts rows
//     in content-stable order — fnv1a64(payload bytes) ASC, then itemID ASC
//     in compact() or the full VectorRecordKey ASC at the store — so
//     identical content yields an identical graph across independent builds
//     even though item UUIDs differ per provisioning. Incremental single-row
//     inserts keep ARRIVAL order: only bulk rebuilds guarantee cross-run
//     identity; the next bulk rebuild (a retrain's post-publish rebuild, a shadow
//     swap) or BETA compact() converges an incrementally-grown graph.
//   - PARALLEL bulk build: every bulk rebuild goes through buildBulk, which
//     links rows in fixed batches with the neighbour searches on worker
//     threads and every graph write in a fixed sequential order. The graph is
//     identical across runs and thread counts; HNSWBuildTests pins one golden
//     digest.
//   - Stored norms: each node's norm is computed once at node creation and
//     every distance call reuses it (bit-identical to recomputing it).
//   - Crossover threshold: 5,000 vectors per modelID partition. Below this
//     count FloatBruteForceIndex is faster (see §Crossover in hnswDefaultThreshold.swift).
//   - Nearest only. Farthest queries still use FloatBruteForceIndex regardless
//     of corpus size — anti-similarity with HNSW requires a full-graph scan
//     and provides no speed benefit.
//
// Storage contract:
//   The graph (neighbour lists) lives in the `hnsw_graph` SQLite table as
//   packed Int32 BLOBs. Vectors are owned by the HNSWIndex itself (one flat
//   Float array for all nodes, plus one stored norm per node). At/above the threshold, VectorStore routes nearest-
//   float queries through HNSWIndex; below it, FloatBruteForceIndex is used.
//
// Cadence duties:
//   ALPHA  (30 s)  — extreme vocabulary drift starts a corpus reindex; no graph duty.
//   THETA  (24 h)  — basis retrain → re-embed → publish; no graph duty. CorpusKit's
//                    post-publish loop then calls rebuildHNSWIndex per trained model.
//   BETA   (7 d)   — tombstone sweep + compact (wear, not staleness).
//   OMEGA  (14 d)  — retires dreamed tunnels, not graph nodes.
//
// Sync policy:
//   hnsw_graph table is NEVER included in ConvergenceKit sync exports.
//   The graph is a rebuildable derived accelerator; device-local only.

import Foundation
import MootProductIdentity
import OSLog

let hnswLog = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "SynapseKit.HNSWIndex")

// MARK: - HNSWIndex

/// Approximate nearest-neighbour index for the float32 dense lane.
///
/// Implements HNSW (Malkov & Yashunin 2018) over resident float32 vectors. Owns
/// both the graph structure (neighbour lists, megabytes) and the flat vector and
/// norm arrays (for distance computation without a separate vector store lookup). At/above the
/// crossover threshold VectorStore routes nearest-float queries here; below the
/// threshold FloatBruteForceIndex is the active index.
///
/// This is an APPROXIMATE index. FloatBruteForceIndex is the conformance oracle.
/// A test checks mean recall@10 ≥90% across ten queries on 200 vectors.
///
/// Thread-safety: actor. Mutation (insert, tombstone, compact, clear) is actor-
/// isolated. Search is read-only over the current frozen state.
public actor HNSWIndex {

    /// All nodes in insertion order. A node's array index is its graph node_id (Int32).
    var nodes: [Node] = []

    /// itemID → node array index. O(1) lookup by item_id.
    var nodeIndex: [String: Int32] = [:]

    /// Current graph entry point (top-layer seed for search). Nil when empty.
    var entryPoint: Int32? = nil

    /// Highest layer currently in use (0 = all nodes at layer 0 only).
    var maxLayer: Int = 0

    /// Every node's float32 vector, flat: node `i` owns
    /// `vectors[i * dim ..< (i + 1) * dim]`. One contiguous array instead of a
    /// byte buffer per node, so a distance call reads floats directly with no
    /// per-element LE decode.
    var vectors: [Float] = []

    /// Every node's Euclidean norm, `norms[i]` for node `i`, computed ONCE when
    /// the node is created (`hnswVectorNorm`). The cosine distance divides by
    /// the product of the two norms; storing the node's side removes a full
    /// sum-of-squares pass from every distance call. `hnswNoVectorNorm` marks a
    /// node with no usable vector.
    var norms: [Float] = []

    // MARK: - Generation identity (shadow-swap)

    /// Shadow-swap generation this graph was built or loaded for. Set at
    /// rebuild time (VectorStore._rebuildHNSWIndexAttempt calls setGeneration
    /// with the serving generation; a graph grown only by inserts stays 0) or load time
    /// (loadFromGraphRows sets it from the expectedGeneration parameter).
    /// A generation mismatch at query time means
    /// this graph does not represent the current serving set — treat as absent
    /// and fall back to exact scan.
    var _generation: Int64 = 0

    // MARK: - RNG (SplitMix64)

    /// SplitMix64 state. Seeded at init; same seed + insertion order → same graph.
    var rngState: UInt64

    // MARK: - Stride

    /// Byte count per vector (float32 stride = dim × 4). Set on first insert.
    /// Nil before any node is inserted.
    var vectorStride: Int? = nil

    // MARK: - Init

    /// Construct an empty HNSW index.
    ///
    /// - Parameter seed: SplitMix64 initial state. Default 42. Override in
    ///   tests to explore different graph shapes with the same data set.
    public init(seed: UInt64 = 42) {
        self.rngState = seed
    }
}
