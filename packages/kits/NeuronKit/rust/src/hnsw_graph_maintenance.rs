// hnsw_graph_maintenance.rs
//
// Seam for DreamingDaemon's HNSW graph maintenance duties: the two weekly
// BETA operations (tombstone compaction, superseded-generation reclaim)
// that keep the approximate float-lane NN index and the vector rows tidy.
//
// ── Design rationale ─────────────────────────────────────────────────────
// HNSWIndex (SynapseKit) is an approximate nearest-neighbour index for the
// float lane (Lane D). It activates at/above a configurable threshold
// (default 5 000 vectors per modelID partition). Only BETA calls this seam.
// ALPHA and THETA graphs are rebuilt by CorpusKit, not through this seam:
//
//   ALPHA (30 s) — extreme vocabulary drift triggers a reindex (via
//     CorpusGrowthProbe.reindex), which drains the THETA retrain path
//     below.
//
//   THETA (24 h) — the daily basis retrain publishes through CorpusKit's
//     `publish_shadow_registry_into`. CorpusKit's post-publish per-model
//     loop then calls `vector_store.rebuild_hnsw_index(model_id)` for each
//     trainable model. THETA calls nothing on this seam.
//
//   BETA (7 d) — tombstones accumulate when items are updated or deleted.
//     BETA compaction rebuilds the live-node graph, discarding tombstoned
//     entries and dead edges. A compacted graph has better cache locality
//     and no wasted memory from stale node slots.
//
//   OMEGA (14 d) — retires dreamed tunnels. No HNSW duty.
//
// ── Seam idiom ───────────────────────────────────────────────────────────
// Mirrors the `ThetaBasisRetrainHook` injection pattern: the trait is pure
// (no SynapseKit import in the daemon itself), the production adapter holds
// a VectorStore reference and delegates to its public HNSW maintenance
// surface. `DreamingDaemon`'s `_with_hnsw` method variants accept an
// `Option<&mut M>` so passing `None` safely disables all HNSW duties for
// tests that do not wire a VectorStore.
//
// ── Failure handling ─────────────────────────────────────────────────────
// Maintenance failures are non-fatal: a stale or missing HNSW graph
// degrades nearest-query performance (falls back to exact scan) but does
// not break correctness. Methods return `bool`; `false` signals a captured
// failure so the caller can log and continue.

// ── Trait ─────────────────────────────────────────────────────────────────

mod in_memory_hnsw_graph_maintenance;
mod in_memory_hnsw_graph_maintenance_impl;
mod hnsw_graph_maintenance_for_in_memory_hnsw_graph_maintenance;
mod hnsw_graph_maintenance_for_box;

pub use in_memory_hnsw_graph_maintenance::InMemoryHNSWGraphMaintenance;

/// Seam for `DreamingDaemon`'s HNSW graph maintenance duties.
///
/// Injected into `DreamingDaemon`'s `_with_hnsw` method variants. The daemon
/// calls `compact_float_index_tombstones` and `reclaim_superseded_generations`
/// at the BETA REM cadence. ALPHA and THETA call nothing on this seam: their
/// retrain publishes through CorpusKit's `publish_shadow_registry_into`, and
/// CorpusKit's post-publish per-model loop calls
/// `vector_store.rebuild_hnsw_index(model_id)` for each trainable model.
/// Tests supply `InMemoryHNSWGraphMaintenance`.
///
/// All methods are synchronous: the Rust daemon has no async runtime.
///
/// Returns `true` on success, `false` on a captured failure. The daemon
/// continues on failure (non-fatal, performance-degrading only) and emits
/// an Intellectus counter for operator visibility.
///
/// Both duties run in every BETA cycle when a handle is wired; the daemon gates
/// neither on a lane.
/// The trait has no clear method: no cadence clears a graph. The production
/// caller is `AutonomicGovernor`, which passes its host-injected
/// `Box<dyn HNSWGraphMaintenance + Send>` handle to `run_beta_cycle_with_hnsw`.
pub trait HNSWGraphMaintenance {
    /// Compact HNSW tombstones across all active graph partitions (BETA duty).
    ///
    /// Called weekly. Each active HNSWIndex rebuilds from its live nodes,
    /// discarding tombstoned entries and dead edges accumulated since the last
    /// compaction.
    ///
    /// `now_epoch_secs` is the caller-injected cycle timestamp.
    fn compact_float_index_tombstones(&mut self, now_epoch_secs: f64) -> bool;

    /// Delete vector rows whose generation is neither the serving generation
    /// nor an active 'building' shadow, for all models (BETA duty).
    ///
    /// Called weekly alongside `compact_float_index_tombstones`. Idempotent
    /// and resumable: killing mid-reclaim and re-running finishes without error
    /// and changes no query result. Returns `true` on success, `false` on a
    /// captured failure (non-fatal — correctness is unaffected; the rows stay
    /// reclaimable by the next BETA cycle).
    ///
    /// NO default implementation: an unwired conformer is invisible to the test
    /// suite, so both production and test conformers must implement this explicitly.
    ///
    /// `now_epoch_secs` is the caller-injected cycle timestamp (unused by most
    /// implementations today but kept for future telemetry).
    fn reclaim_superseded_generations(&mut self, now_epoch_secs: f64) -> bool;
}
