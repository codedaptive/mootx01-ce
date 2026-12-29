// codechi:test zit
//! HNSW graph maintenance seam tests.
//!
//! Guards the two `_with_hnsw` methods on `DreamingDaemon` that wire
//! HNSW maintenance into the ALPHA and BETA dreaming cadences. THETA has no
//! seam variant: its retrain publishes through `publish_shadow_registry_into`,
//! and CorpusKit's post-publish loop calls `rebuild_hnsw_index` per trainable model.
//!
//! Covered:
//!   ALPHA seam — `check_corpus_growth_with_hnsw` fires `probe.reindex` when
//!     vocabulary growth crosses the threshold; no `clear_float_index` fires
//!     (the seam has no clear method, so the no-clear guarantee is compile-time).
//!   ALPHA seam — reindex does not fire when growth is below threshold.
//!   ALPHA seam — None path is safe (hnsw=None behaves like base method).
//!   BETA seam — `run_beta_cycle_with_hnsw` calls `compact_float_index_tombstones`
//!     once per invocation.
//!   BETA seam — compact fires even when consolidated map is empty.
//!   BETA seam — compact failure is non-fatal; base timestamp still advances.
//!   BETA seam — None path is safe.

use neuron_kit::dreaming_cycle::{DreamingDaemon, DreamingPolicy, InMemoryCorpusGrowthProbe};
use neuron_kit::hnsw_graph_maintenance::InMemoryHNSWGraphMaintenance;

// ─── Constants ───────────────────────────────────────────────────────────────

const T0: f64 = 1_700_000_000.0;

// ─── Helper ──────────────────────────────────────────────────────────────────

/// A fresh daemon with a low reindex threshold (floor=5, fraction=0.0) so a
/// small vocabulary bump triggers the growth gate in ALPHA tests.
fn low_threshold_daemon() -> DreamingDaemon {
    let mut d = DreamingDaemon::new(DreamingPolicy::default());
    d.set_reindex_vocab_growth_floor(5);
    d.set_reindex_vocab_growth_fraction(0.0);
    d
}

// ─── ALPHA seam ──────────────────────────────────────────────────────────────

/// `check_corpus_growth_with_hnsw` fires `probe.reindex` when vocabulary growth
/// crosses the threshold. No `clear_float_index` fires: the seam has no clear
/// method, and the graph rebuild after the reindex is CorpusKit's
/// (`rebuild_hnsw_index` per trainable model), not a seam call.
#[test]
fn alpha_hnsw_reindex_fires_no_clear_compile_time() {
    let _guard = crate::serial::shared();
    let mut daemon = low_threshold_daemon();
    let mut hnsw = InMemoryHNSWGraphMaintenance::new();

    // First call establishes baseline (vocab=10). No reindex fires.
    let mut probe = InMemoryCorpusGrowthProbe::new(10);
    daemon.check_corpus_growth_with_hnsw(T0, &mut probe, Some(&mut hnsw));
    assert!(probe.reindex_calls.is_empty(), "no reindex on baseline establishment");

    // Second call: vocab grows above threshold (floor=5). Reindex fires.
    probe.vocab = 16;
    daemon.check_corpus_growth_with_hnsw(T0 + 30.0, &mut probe, Some(&mut hnsw));

    assert_eq!(probe.reindex_calls.len(), 1, "reindex must fire exactly once when threshold crossed");
    // clear_float_index is absent from the trait: no assertion needed.
}

/// `check_corpus_growth_with_hnsw` does not fire reindex when vocabulary growth
/// is below the trigger threshold.
#[test]
fn alpha_hnsw_reindex_does_not_fire_below_threshold() {
    let _guard = crate::serial::shared();
    let mut daemon = low_threshold_daemon();
    let mut hnsw = InMemoryHNSWGraphMaintenance::new();

    // Establish baseline at vocab=10.
    let mut probe = InMemoryCorpusGrowthProbe::new(10);
    daemon.check_corpus_growth_with_hnsw(T0, &mut probe, Some(&mut hnsw));

    // Vocab grows by only 3, below the floor of 5.
    probe.vocab = 13;
    daemon.check_corpus_growth_with_hnsw(T0 + 30.0, &mut probe, Some(&mut hnsw));

    assert!(probe.reindex_calls.is_empty(), "reindex must not fire below threshold");
}

/// `check_corpus_growth_with_hnsw` with `hnsw: None` behaves identically to
/// `check_corpus_growth` (no HNSW side effect, no panic).
#[test]
fn alpha_hnsw_none_path_is_safe() {
    let _guard = crate::serial::shared();
    let mut daemon = low_threshold_daemon();
    let mut probe = InMemoryCorpusGrowthProbe::new(10);

    // Baseline.
    daemon.check_corpus_growth_with_hnsw::<_, InMemoryHNSWGraphMaintenance>(
        T0, &mut probe, None);
    // Growth fires.
    probe.vocab = 16;
    daemon.check_corpus_growth_with_hnsw::<_, InMemoryHNSWGraphMaintenance>(
        T0 + 30.0, &mut probe, None);

    assert_eq!(probe.reindex_calls.len(), 1, "reindex must fire with hnsw=None");
}

// ─── BETA seam ───────────────────────────────────────────────────────────────

/// `run_beta_cycle_with_hnsw` calls `compact_float_index_tombstones` once per
/// invocation.
#[test]
fn beta_hnsw_compact_fires_per_cycle() {
    let _guard = crate::serial::shared();
    let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
    let mut hnsw = InMemoryHNSWGraphMaintenance::new();

    let report = daemon.run_beta_cycle_with_hnsw(T0, Some(&mut hnsw));

    assert!(report.is_none(), "BETA returns None (no proposals)");
    assert_eq!(hnsw.compact_calls, vec![T0],
        "compact_float_index_tombstones must fire with the cycle timestamp");
}

/// `run_beta_cycle_with_hnsw` compact fires even when consolidated is empty
/// (nothing to prune — compaction is independent of the prune outcome).
#[test]
fn beta_hnsw_compact_fires_on_empty_state() {
    let _guard = crate::serial::shared();
    let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
    let mut hnsw = InMemoryHNSWGraphMaintenance::new();

    // No consolidated entries seeded — BETA prune is a no-op.
    daemon.run_beta_cycle_with_hnsw(T0, Some(&mut hnsw));

    assert_eq!(hnsw.compact_calls.len(), 1,
        "compact must fire even when consolidated map is empty");
}

/// HNSW compact failure (`fail_all: true`) is non-fatal: base BETA cycle
/// advances the timestamp regardless.
#[test]
fn beta_hnsw_compact_failure_is_non_fatal() {
    let _guard = crate::serial::shared();
    let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
    let mut hnsw = InMemoryHNSWGraphMaintenance::failing();

    daemon.run_beta_cycle_with_hnsw(T0, Some(&mut hnsw));

    assert!(hnsw.compact_calls.is_empty(),
        "failing compact records no call (non-fatal)");
    let state = daemon.daemon_state();
    assert_eq!(state.last_beta_run_epoch_secs, Some(T0),
        "BETA timestamp must advance even when HNSW compact fails");
}

/// `run_beta_cycle_with_hnsw` with `hnsw: None` behaves identically to
/// `run_beta_cycle` (no HNSW side effect, no panic).
#[test]
fn beta_hnsw_none_path_is_safe() {
    let mut daemon = DreamingDaemon::new(DreamingPolicy::default());

    let report = daemon.run_beta_cycle_with_hnsw::<InMemoryHNSWGraphMaintenance>(T0, None);

    assert!(report.is_none(), "BETA returns None with hnsw=None");
    let state = daemon.daemon_state();
    assert_eq!(state.last_beta_run_epoch_secs, Some(T0),
        "BETA timestamp must advance with hnsw=None");
}
