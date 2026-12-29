// HNSWGraphMaintenance.swift
//
// Seam for DreamingDaemon's HNSW graph maintenance duties: BETA's two
// cadence-bound operations (tombstone compaction and superseded-generation
// reclaim) that keep the approximate float-lane NN index in shape.
//
// ── Design rationale ─────────────────────────────────────────────────────
// HNSWIndex (SynapseKit) is an approximate nearest-neighbour index for the
// float lane (Lane D). It activates at/above a configurable threshold
// (default 5 000 vectors per modelID partition). Only BETA has maintenance
// duties on this seam. ALPHA and THETA have none: their retrain publishes
// through CorpusKit's `publishShadowRegistry(modelIDs:into:)`, and
// CorpusKit's post-publish loop rebuilds each trainable model's graph:
//
//   ALPHA (30 s) — extreme vocabulary drift triggers a corpus reindex
//     (via CorpusGrowthProbe.reindex, which drains the retrain-basis duty).
//     No duty on this seam for ALPHA.
//
//   THETA (24 h) — the daily basis retrain (ThetaBasisRetrainHook). No
//     duty on this seam for THETA.
//
//   BETA (7 d) — tombstones accumulate when items are updated or deleted.
//     BETA compaction rebuilds the live-node graph, discarding tombstoned
//     entries and dead edges. A compacted graph has better cache locality
//     and no wasted memory from stale node slots. BETA also reclaims
//     superseded-generation vector rows left 'pending-reclaim' after a
//     shadow swap publish. Reclamation is idempotent and resumable.
//
//   OMEGA (14 d) — retires dreamed tunnels. No HNSW duty.
//
// ── Seam idiom ───────────────────────────────────────────────────────────
// Mirrors the `ThetaBasisRetrainHook` injection pattern: the protocol is
// pure (no SynapseKit type in any signature, and no SynapseKit import in
// this package at all). The production adapter,
// `EstateHNSWGraphMaintenance`, holds a `VectorStore` reference and
// delegates to its public HNSW maintenance surface. It lives in
// AriaMcpKit/Sources/AriaResident because it is the half that holds
// storage, and NeuronKit may not (B-1). The daemon stores it
// as `private let hnswMaintenance: (any HNSWGraphMaintenance)?` so nil
// safely disables all HNSW duties in tests that do not wire a VectorStore.
//
// ── Failure handling ─────────────────────────────────────────────────────
// Maintenance failures are non-fatal: a stale or missing HNSW graph
// degrades nearest-query performance (falls back to exact scan) but does
// not break correctness. DreamingDaemon catches errors and emits an
// Intellectus metric for operator visibility.

import Foundation

// MARK: - Protocol

/// Seam for DreamingDaemon's HNSW graph maintenance duties.
///
/// Injected into `DreamingDaemon`. The daemon calls the two methods at BETA to
/// keep the approximate float-lane nearest-neighbour graph compact and the
/// estate free of superseded generations. THETA and ALPHA are maintained by
/// the retrain's publish-then-rebuild path in CorpusKit
/// (`publishShadowRegistry(modelIDs:into:)`, then `rebuildHNSWIndex(for:)` per
/// trainable model), not by this seam.
/// `EstateHNSWGraphMaintenance` is the production adapter; tests use in-memory
/// fakes.
///
/// - Note: A nil `hnswMaintenance` in `DreamingDaemon.init` silently disables
///   every duty on this seam (correct for tests that wire no vector store).
///   Both duties run in every BETA cycle when a handle is wired; the daemon
///   gates neither on a lane.
public protocol HNSWGraphMaintenance: Sendable {

    /// Compact HNSW tombstones across all active graph partitions (BETA duty).
    ///
    /// Called weekly. Each active HNSWIndex rebuilds from its live nodes,
    /// discarding tombstoned entries and dead edges accumulated since the last
    /// compaction.
    ///
    /// - Parameter now: Deterministic timestamp from the caller.
    func compactFloatIndexTombstones(now: Date) async throws

    /// Reclaim superseded-generation vector rows from the estate (BETA duty).
    ///
    /// Called alongside `compactFloatIndexTombstones` in every BETA cycle.
    /// Deletes `vectors` and `hnsw_graph` rows whose generation is neither
    /// the model's current serving generation nor an active shadow build,
    /// then clears the 'pending-reclaim' registry state. The operation is
    /// idempotent and resumable: a kill mid-run and a second call finish
    /// without error and produce no incorrect query results (the serving
    /// generation is committed before reclamation begins).
    ///
    /// No default implementation is provided intentionally. An unwired
    /// conformer must be a compile error — a silent no-op would make the
    /// difference between "reclamation works" and "reclamation never wired"
    /// invisible to tests.
    ///
    /// - Parameter now: Deterministic timestamp from the caller.
    func reclaimSupersededGenerations(now: Date) async throws
}
