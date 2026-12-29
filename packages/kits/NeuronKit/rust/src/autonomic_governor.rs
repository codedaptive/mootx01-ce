//! Resident Autonomic Governor.
//!
//! Drives the Brain's cadence work — dreaming (NeuronKit) and maintenance
//! (NeuronKit) — on each daemon's own interval.
//!
//! # Layering
//!
//! The governor lives in NeuronKit. AriaMcpKit is the HOST that starts it and
//! injects host-coupled concerns as abstractions so NeuronKit never imports
//! AriaMcpKit or observer-sink. The topology snapshot write is injected via the
//! `GovernorTopologySink` trait (this crate); the AriaMcpKit host provides an
//! implementation backed by `observer_sink::StatsStore`.
//!
//! # Live estate wiring
//!
//! The governor holds the SAME `Arc<Mutex<EstateCoordinator>>` and `EstateHandle`
//! as the HTTP transport — they are the same Arc, so both the governor thread and
//! `run_http_loop` operate on the same live estate. The Mutex serializes all
//! coordinator access.
//!
//! Per tick:
//!   1. Lock the coordinator. Each dreaming pump builds its
//!      EstateDreamingReader when its cadence gate is due. The readers borrow
//!      the coordinator, so the lock is held for the whole pump block.
//!   2. Construct each dreaming sink over the same locked coordinator, so its
//!      writes go through GLK.
//!   3. Run `dreaming.pump(now, &session_id, &reader, &reward, &mut sink)`. The
//!      maintenance engine is not pumped by the tick: the three
//!      maintenance-family standing signals (maintenance-daemon, decay-sweep,
//!      by-reference-validity) each run one category of it through
//!      `MaintenanceDaemon::run_cycle_scoped` when the scheduler fires them.
//!
//! # Lock contention note
//!
//! The dreaming pump block holds `Arc<Mutex<EstateCoordinator>>` while it reads
//! and writes. At its 300 s cadence this is negligible contention, but any
//! HTTP tool-call that arrives during the pump block will block for the duration
//! of the coordinator reads it performs (all_drawers, all_tunnels,
//! recent_recall_traces). These reads are fast in-memory scans for the default
//! in-memory backend and WAL-mode reads for SQLite. Contention is acceptable at
//! the current cadence. It rises if the estate grows past 100 k rows or the
//! cadence drops below 5 s.
//!
//! # Determinism (ARIA_MCP_SPEC §9 / §17)
//!
//! The loop is the ONLY scheduler. It reads the injected `clock` once per tick
//! (the construction default is the system clock) and injects that `now_epoch_secs` into
//! every daemon's `pump` call. The daemons themselves NEVER read the system
//! clock — the conformance contract. Each daemon self-gates on its own
//! interval; `pump(now)` returns `None` until the interval has elapsed, so the
//! loop ticks at a coarse base granularity and lets each daemon decide whether
//! to fire.
//!
//! # Resilience
//!
//! An error in one daemon's pump is logged to stderr and the loop continues —
//! the Autonomic Governor must never crash the daemon. The stop flag breaks the
//! loop cleanly for tests and process shutdown.
//!
//! # Policy
//!
//! Cadence policy comes from manifest-backed policy stores, so an operator's
//! policy survives restarts. When nothing is persisted the defaults apply:
//! dreaming 300 s, the SPEC's C-1 `tickIntervalMs` 300 000, and maintenance
//! 5 min, a default the SPEC does not hold.
//!
//! # Standing signals
//!
//! The governor owns this estate's standing-signal scheduler (a
//! `SerialLaneScheduler<CoordinatorDispatcher>` from GLK) and ticks it each
//! iteration.
//! Registration attempts to mint the lane through GLK; each tick retries while
//! registrations are pending. An unregistered governor mints no lane. A failed
//! mint is logged, leaves no lane (`signals_ticked == false`), and retains pending
//! registrations under stable caller IDs for ordered replay.
//! AriaMcpKit's `EstateHost::launch` (resident HTTP path) calls
//! `register_default_standing_signals` once at startup so the live path ticks
//! the architecture-spec §11.2 signals through real propose/associate verbs.
//!
//! The scheduler lives in the governor rather than the GLK coordinator because
//! the production dispatcher (`CoordinatorDispatcher`) holds an
//! `Arc<Mutex<EstateCoordinator>>`; a coordinator-owned scheduler would close a
//! reference cycle. The governor holds the `coord`/`handle` inputs needed by
//! `CoordinatorDispatcher::new` and GLK's lane factory. The registration methods
//! (`register_default_standing_signals` / `register_standing_signal`) are the
//! producer seam: signal producers register their specs here and write their
//! outputs to GLK `recall::{GraphCache, PreferenceStore}`.
//!
//! # Topology snapshot duty
//!
//! The topology snapshot duty fires on a 5-minute cadence (default, `MOOTX01_TOPOLOGY_CADENCE_SECONDS` overrides). It reads
//! the full estate through the GeniusLocusKit coordinator (`all_drawers`,
//! `all_tunnels`, `recall_kg_facts`), runs `NeuronKit.graphTopology` (Louvain + centrality), and
//! writes the payload to `observer_sink::StatsStore::write_topology_snapshot`.
//! The storage key and telemetry tag are the same uppercase hyphenated estate UUID,
//! matching Swift's `UUID.uuidString` and AriaMcpKit's `GET /api/graph` lookup.
//!
//! Math is `neuron_kit::topology_analysis::graph_topology` (Louvain + centrality),
//! followed by wire-shape serialization and the snapshot write. Two cheap escapes
//! precede the expensive work:
//!   1. the monitoring gate — the duty is skipped while the stats store's
//!      live monitoring flag is off ("off is free"; store-read failures fail
//!      OPEN so a transient error never silently freezes topology);
//!   2. the inputs dirty token — an unchanged estate skips the math, encode,
//!      and write, so `generatedTs` means "when the content last changed".
//!
//! The stats store arrives as the topology sink, wired at construction by
//! AriaMcpKit's `EstateHost::launch`. Tests pass `None` (no store needed).
//!
//! # Pool reducer (novel-token merge-back) + live tagger swap
//!
//! NEAR-REALTIME (`MOOTX01_POOL_REDUCE_CADENCE_SECONDS`, default 0 = every tick)
//! the governor drives `lattice_lib::pool_reduce`, folding accumulated novel-token
//! submissions from the LatticeLib pool directory into the writable
//! WordClassTable artifact, then atomically swaps the running tagger onto the
//! merged table via `lattice_lib::swap_global_table_from_precedence`. The reducer
//! seeds, reconciles and loads the artifact before scanning; an empty/absent pool
//! returns `is_noop()` even after a reseed and triggers no swap. A NON-NOOP reduce
//! can publish the table in-session for the tagger / FDC encode path's next read
//! (cookbook §1.3/§2.2). The reduce latency floor is `MOOTX01_BRAIN_TICK_MS`.
//!
//! # Base tick
//!
//! Read from env `MOOTX01_BRAIN_TICK_MS` at construction (default 5000 ms).
//! This is the sampling resolution for the daemons' own (longer) cadences,
//! not a cadence itself.
//
// Over 150 lines: module docs, the `AutonomicGovernor` struct (its private
// fields stay visible to the child impl files) and the inline tests.

mod estate_corpus_growth_probe;
mod corpus_growth_probe_for_estate_corpus_growth_probe;
mod retrain_basis_duty_run;
mod run_retrain_basis_duty;
mod theta_retrain_basis_duty;
mod alpha_retrain_basis_duty;
mod parse_tick_ms;
mod parse_topology_cadence_ms;
mod autonomic_governor_impl;
mod parse_pool_reduce_cadence_ms;
mod graph_centrality_scan_node_cap;
mod pool_reduce_file_cap;
mod preference_traces_window_limit;
mod epoch_secs_to_iso8601;
mod days_to_ymd;
mod graph_analytics_handler;
mod run_graph_analytics_if_changed;
mod run_signature_gated_duty;
mod governor_report;
mod governor_stop;
mod governor_stop_impl;
mod governor_thread;
mod governor_thread_impl;
mod drop_for_governor_thread;
mod panic_message;
mod system_time_to_nanos;
mod tick_signals_lane;
mod load_dreaming_policy;
mod graph_centrality_duty;
mod preference_duty;
mod live_drawer_count;
mod estate_change_signature;
mod topology_inputs_token;
mod topology_inputs_token_impl;
mod topology_snapshot_edge_type;
mod tunnel_kind_spelling;
mod tunnel_lifecycle_spelling;
mod tunnel_strength_spelling;
mod sensitivity_spelling;
mod tunnel_sensitivity_read_up;
mod topology_drawer_sensitivity;
mod topology_tunnel_input;
mod topology_snapshot_edge_json;
mod topology_snapshot_node_json;
mod topology_snapshot_nodes_json;
mod drawer_trust_spelling;
mod drawer_state_spelling;
mod drawer_confidence_spelling;
mod topology_containment;
mod topology_fact_counts;
#[cfg(test)]
mod topology_encoding_tests;
#[cfg(test)]
mod topology_test_fixtures;
#[cfg(test)]
mod topology_snapshot_window_gate_tests;
#[cfg(test)]
mod run_signature_gated_duty_tests;
mod graph_window_ms;
mod set_topology_window_ms;
mod topology_snapshot_outcome;
mod topology_window_state;
mod topology_snapshot_window_gate;
mod topology_rows;
mod topology_snapshot_reads;
mod topology_snapshot_duty;
mod topology_drawer_dead;
mod topology_tombstone_instants;
mod topology_drawer_inputs;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicU64;
use std::sync::{Arc, Mutex};
use std::time::SystemTime;
use genius_locus_kit::{
    EstateCoordinator, EstateHandle, SchedulerCoordinatorDispatcher, SchedulerSignalID,
    SchedulerSignalSpec, SerialLaneScheduler,
};
use crate::{
    DreamingDaemon, DreamingPolicy, DreamingPolicyStore, MaintenanceDaemon, MaintenancePolicyStore,
};
use crate::governor_topology_sink::GovernorTopologySink;
use crate::dreaming_state_save_gate::DreamingStateSaveGate;

pub use graph_centrality_scan_node_cap::GRAPH_CENTRALITY_SCAN_NODE_CAP;
pub use pool_reduce_file_cap::POOL_REDUCE_FILE_CAP;
pub use preference_traces_window_limit::PREFERENCE_TRACES_WINDOW_LIMIT;
pub use graph_analytics_handler::GraphAnalyticsHandler;
pub use governor_report::GovernorReport;
pub use governor_stop::GovernorStop;
pub use governor_thread::GovernorThread;
pub use topology_inputs_token::TopologyInputsToken;
use topology_window_state::TopologyWindowState;

#[cfg(test)]
use epoch_secs_to_iso8601::epoch_secs_to_iso8601;
#[cfg(test)]
use topology_snapshot_edge_type::topology_snapshot_edge_type;
#[cfg(test)]
use topology_drawer_sensitivity::topology_drawer_sensitivity;
#[cfg(test)]
use topology_tunnel_input::topology_tunnel_input;
#[cfg(test)]
use topology_snapshot_edge_json::topology_snapshot_edge_json;
#[cfg(test)]
use topology_snapshot_node_json::topology_snapshot_node_json;

/// The resident Autonomic Governor.
///
/// Wired to the LIVE default estate through:
/// - `coord`: the same `Arc<Mutex<EstateCoordinator>>` the HTTP transport uses
/// - `handle`: the default estate's handle
///
/// Construction:
///   `AutonomicGovernor::new(coord, handle)`.
///
/// `run_loop` drives the governor until `stop()` is called or the stop flag is
/// set. `tick(now)` exposes one iteration for deterministic tests.
pub struct AutonomicGovernor {
    dreaming: DreamingDaemon,
    /// The estate's maintenance engine. Shared with the maintenance-family
    /// standing-signal cycles (`maintenance_tombstone_cycle` and siblings),
    /// which are the engine's only drive; the tick itself never pumps it.
    maintenance: Arc<Mutex<MaintenanceDaemon>>,
    /// Manifest-backed policy stores. The governor saves each
    /// daemon's cycle state through these after a tick that runs a cycle (the
    /// dreaming state only when it changed) so a restart resumes the prior
    /// run's idempotency/cycle memory. Held as boxed trait
    /// objects so the in-memory store can be swapped in.
    dreaming_policy_store: Box<dyn DreamingPolicyStore + Send>,
    maintenance_policy_store: Box<dyn MaintenancePolicyStore + Send>,
    /// Skips the dreaming state save when the state equals the last counted
    /// save (seeded with the state loaded at construction).
    dreaming_state_save_gate: DreamingStateSaveGate,
    /// Policy: tick_interval_ms for computing the dreaming reward window.
    dreaming_policy: DreamingPolicy,
    /// Shared coordinator — same Arc as the HTTP transport; Mutex serializes
    /// all estate reads (coordinator snapshot) and HTTP tool-call writes.
    coord: Arc<Mutex<EstateCoordinator>>,
    /// The estate targeted by this governor.
    handle: EstateHandle,
    /// Base tick interval — the sampling resolution for the daemons' own
    /// (longer) intervals. Not a cadence itself.
    base_tick_ms: u64,
    /// Stop signal. `stop()` latches it and wakes the inter-tick sleep; `run_loop`
    /// checks it between ticks, never mid-tick. Safe to set from any thread.
    stop: GovernorStop,
    /// Ticks the run loop has completed. Shared so a host or test can read the
    /// count after `spawn` has moved the governor onto its thread.
    loop_ticks_completed: Arc<AtomicU64>,
    /// Host-injected topology snapshot sink. None = no write (telemetry
    /// disabled). The AriaMcpKit host provides an implementation backed by
    /// `observer_sink::StatsStore` in resident HTTP mode.
    /// The cadence gate fires regardless of whether the sink is present —
    /// topology_snapshot_fired reflects cadence only, not sink presence.
    topology_sink: Option<Box<dyn GovernorTopologySink>>,
    /// Topology snapshot cadence in milliseconds (default 300 000 = 5 min).
    /// Overridden by MOOTX01_TOPOLOGY_CADENCE_SECONDS at construction.
    topology_cadence_ms: u64,
    /// Epoch-seconds of the last topology snapshot fire. None = never fired.
    last_topology_snapshot_secs: Option<f64>,
    /// Host-injected graph-analytics cadence in milliseconds (default 6 h).
    /// `0` fires every tick. With no handler the duty is a no-op, but the cadence
    /// gate still advances so the interval resets correctly.
    graph_analytics_cadence_ms: u64,
    /// Epoch-seconds of the most recent graph-analytics dispatch. None = never
    /// fired, so the scan fires immediately on the first tick.
    last_graph_analytics_secs: Option<f64>,
    last_graph_analytics_signature: Option<String>,
    /// Host's (AriaMcpKit's) CognitionKit-based Keystones + Constellation scan,
    /// called with the shared coordinator, estate handle, and deterministic `now`.
    /// None = no scan runs: the cadence gate still advances and the report still
    /// sets `graph_analytics_fired` on each fire. Injection keeps NeuronKit from
    /// importing CognitionKit, which depends on NeuronKit.
    graph_analytics_handler: Option<GraphAnalyticsHandler>,
    /// Graph-centrality producer cadence in milliseconds (default 21 600 000 =
    /// 6 h). The producer reads
    /// the estate structure graph, computes per-drawer eigenvalue centrality via
    /// the keystones oracle, and registers the `GraphCache` the recall `graph`
    /// column reads.
    graph_centrality_cadence_ms: u64,
    /// Epoch-seconds of the last graph-centrality producer fire. None = never
    /// fired, so the first tick produces immediately (the `graph` column is live
    /// from startup rather than dark for one cadence).
    last_graph_centrality_secs: Option<f64>,
    /// Preference producer cadence in milliseconds (default 600 000 = 10 min).
    /// The producer reads the estate's
    /// recall-trace reward history, fits per-drawer Bradley-Terry preference
    /// strengths via the `learned_preference` oracle, and registers the
    /// `PreferenceStore` the recall `preference` column reads.
    preference_cadence_ms: u64,
    /// Epoch-seconds of the last preference producer fire. None = never fired, so
    /// the first tick produces immediately (the `preference` column is live from
    /// startup rather than dark for one cadence).
    last_preference_secs: Option<f64>,
    last_topology_fingerprint: Option<String>,
    topology_window_ms: u64,
    topology_window: TopologyWindowState,
    /// True once the persisted fingerprint has been loaded (one-shot, on the
    /// first topology duty).
    topology_fingerprint_loaded: bool,
    last_centrality_signature: Option<String>,
    /// Watermark: drawer count at last preference computation. A fit is skipped
    /// while the drawer count is unchanged; tunnel and fact counts do not gate it.
    last_preference_drawer_count: Option<usize>,
    /// Pool-reduce cadence in milliseconds (default 0 = every tick).
    /// Overridden by `MOOTX01_POOL_REDUCE_CADENCE_SECONDS` at construction.
    pool_reduce_cadence_ms: u64,
    /// Epoch-seconds of the last pool-reduce fire. None = never fired (so the
    /// first tick reduces immediately, folding any pool accumulated while the
    /// daemon was down).
    last_pool_reduce_secs: Option<f64>,
    /// Pool directory the reducer scans, resolved once at construction from the
    /// LatticeLib convention (`LATTICE_POOL_DIR` or the platform default).
    pool_dir: PathBuf,
    /// Writable WordClassTable artifact the reducer merges into (sibling of the
    /// pool directory). Resolved once at construction.
    pool_table_artifact: PathBuf,
    /// GC sweep cadence in milliseconds. Default 30 000 (30 s = 2× DrainLease TTL).
    /// When elapsed, `tick` probes the dreaming and signals stream drain leases and
    /// reclaims orphaned cur rows for stale streams left by a crash.
    /// Pass 0 in tests to fire every tick.
    gc_sweep_cadence_ms: u64,
    /// Epoch-seconds of the last GC sweep. None = never fired, so the first tick
    /// sweeps orphaned cur rows left by a crash without waiting for the cadence.
    last_gc_sweep_secs: Option<f64>,
    /// Standing-signal scheduler for this estate, minted through GLK on registration
    /// or a governor tick while registrations are pending. `None` until a mint
    /// succeeds; a failed mint is logged and retried on every tick while registrations
    /// are pending. An unregistered governor mints no lane, and `signals_ticked`
    /// remains false while the lane is absent.
    ///
    /// # Why the scheduler lives in the governor, not the coordinator
    ///
    /// The scheduler is owned here, not by the coordinator: the production
    /// dispatcher `CoordinatorDispatcher` holds an
    /// `Arc<Mutex<EstateCoordinator>>`, so a scheduler owned by the coordinator
    /// would close a reference cycle (coordinator → scheduler → dispatcher →
    /// coordinator). The governor holds the `coord` and `handle` inputs that
    /// `CoordinatorDispatcher::new` and GLK's lane factory need.
    /// The single-serial-lane guarantee is one scheduler per estate, one drainer,
    /// FIFO application.
    ///
    /// Signal producers register their specs through `register_standing_signal` /
    /// `register_default_standing_signals` and write their outputs to GLK
    /// `recall::{GraphCache, PreferenceStore}`.
    scheduler: Option<SerialLaneScheduler<SchedulerCoordinatorDispatcher>>,
    /// Deferred registrations in arrival order: stable caller ID, spec, and original
    /// registration nanoseconds. They are not active signals until replayed.
    pending_signals: Vec<(SchedulerSignalID, SchedulerSignalSpec, i64)>,
    /// Caller ID -> lane ID for replayed specs only. GLK's `register` always mints
    /// an ID and has no register-with-ID API, so this map preserves the caller's
    /// deferred ID for unregister/fire inputs and status outputs. Registrations
    /// made directly on an available lane already have their public ID.
    replayed_signal_ids: BTreeMap<SchedulerSignalID, SchedulerSignalID>,
    /// Host-injected HNSW maintenance handle used by the REM-BETA duty to
    /// compact HNSW tombstones and reclaim superseded vector generations
    /// `None` until the host calls
    /// `set_hnsw_maintenance`; when `None`, the BETA duty runs the base
    /// EWC prune only and skips reclamation.
    ///
    /// The production adapter (`VectorStoreHNSWAdapter` in AriaMcpKit) wraps the
    /// estate's live `Arc<VectorStore>`. Tests supply `InMemoryHNSWGraphMaintenance`.
    /// Mirrors the `topology_sink` host-injection pattern.
    hnsw_maintenance: Option<Box<dyn crate::hnsw_graph_maintenance::HNSWGraphMaintenance + Send>>,
    /// Shared time source for the run loop and maintenance-category closures.
    /// Set with `with_clock` before building closures; each closure retains its clock.
    clock: Arc<dyn Fn() -> SystemTime + Send + Sync>,
    /// Identity source called once for each dreaming entry-point invocation.
    session_id_source: Arc<dyn Fn() -> String + Send + Sync>,
}

// ── ISO8601 round-trip test ───────────────────────────────────────────────────
#[cfg(test)]
mod tests {
    use super::*;
    use super::topology_test_fixtures::empty_tree;
    use crate::recall_window_bound::recall_window_bound;

    #[test]
    fn epoch_to_iso8601_known_value() {
        // 2023-11-14T22:13:20Z = epoch 1700000000
        assert_eq!(epoch_secs_to_iso8601(1_700_000_000), "2023-11-14T22:13:20Z");
    }

    #[test]
    fn epoch_to_iso8601_unix_epoch() {
        assert_eq!(epoch_secs_to_iso8601(0), "1970-01-01T00:00:00Z");
    }

    /// A recall window bound keeps the instant's millisecond: as an upper
    /// bound a whole-second text would floor to the second's start and drop
    /// the traces recalled earlier in that second (LOCUSKIT_SPEC I-7).
    #[test]
    fn recall_window_bound_keeps_the_millisecond() {
        assert_eq!(recall_window_bound(1_700_000_000.0), "2023-11-14T22:13:20.000Z");
        assert_eq!(recall_window_bound(1_700_000_000.9), "2023-11-14T22:13:20.900Z");
        assert_eq!(recall_window_bound(1_700_000_000.0007), "2023-11-14T22:13:20.001Z");
    }

    #[test]
    fn topology_snapshot_maps_internal_lattice_edge_to_public_wire_type() {
        assert_eq!(topology_snapshot_edge_type("lattice"), "nmf_bond");
        assert_eq!(topology_snapshot_edge_type("tunnel"), "tunnel");
        assert_eq!(topology_snapshot_edge_type("kgFact"), "kgFact");
    }

    #[test]
    fn same_count_fact_replacement_changes_topology_fingerprint() {
        use locus_kit::kg_fact::KGFact;
        let first = KGFact::new(
            "fact".into(), "alpha".into(), "relates".into(), "value".into(),
            "drawer-a".into(), 1_700_000_000,
        );
        let replacement = KGFact::new(
            "fact".into(), "beta".into(), "relates".into(), "value".into(),
            "drawer-b".into(), 1_700_000_000,
        );
        let first_token = TopologyInputsToken::new(&[], &[], &[first], &empty_tree());
        let replacement_token = TopologyInputsToken::new(&[], &[], &[replacement], &empty_tree());
        assert_eq!(first_token.fact_count, replacement_token.fact_count);
        assert_ne!(first_token.fingerprint(), replacement_token.fingerprint());
        assert!(first_token.fingerprint().starts_with(&format!(
            "cf{}:", crate::topology_projection::COORDINATE_FRAME_VERSION
        )));
        assert!(!first_token.fingerprint().starts_with("cf1:"));
    }
}

#[cfg(test)]
mod topology_snapshot_growth_tests {
    use super::*;
    use super::topology_test_fixtures::empty_tree;
    use crate::topology_analysis::GraphTopologyEdge;
    use locus_kit::drawer::Drawer;
    use locus_kit::tunnel::Tunnel;
    use locus_kit::tunnel_operational::TunnelKind;

    fn tunnel_row() -> Tunnel {
        let mut tunnel = Tunnel::new(
            "t".into(), "w".into(), "r".into(), "w".into(), "r".into(),
            "label".into(), "test".into(), 1_700_000_000,
        );
        tunnel.source_drawer_id = Some("a".into());
        tunnel.target_drawer_id = Some("b".into());
        tunnel
    }

    pub(super) fn drawer_row() -> Drawer {
        Drawer::new("a", "content", "node", "test", 1_700_000_000, "model")
    }

    fn edge(edge_type: &'static str) -> GraphTopologyEdge {
        GraphTopologyEdge {
            source: "a".into(),
            target: "b".into(),
            edge_type,
            weight: 0.3,
            created_ts: None,
            tombstoned_ts: None,
            kind: None,
            lifecycle: None,
            strength: None,
            contested: false,
            retired: false,
            endorsed: false,
            sensitivity: None,
        }
    }

    #[test]
    fn tunnel_edge_carries_every_kind_spelling() {
        let cases = [
            (TunnelKind::Supersedes, "supersedes"),
            (TunnelKind::References, "references"),
            (TunnelKind::Blocks, "blocks"),
            (TunnelKind::Validates, "validates"),
            (TunnelKind::Contradicts, "contradicts"),
            (TunnelKind::DerivesFrom, "derivesFrom"),
            (TunnelKind::Covers, "covers"),
            (TunnelKind::Elaborates, "elaborates"),
            (TunnelKind::RespondsTo, "respondsTo"),
            (TunnelKind::Parent, "parent"),
        ];
        for (kind, spelling) in cases {
            let mut tunnel = tunnel_row();
            tunnel.kind = kind;
            assert_eq!(topology_tunnel_input(&tunnel).kind.as_deref(), Some(spelling));
        }
    }

    #[test]
    fn tunnel_lifecycle_and_strength_spellings() {
        // Lifecycle is operational bits 3-5; raw 4 (bitmap 32) is undeclared.
        for (bitmap, spelling) in [(0, "active"), (8, "proposed"), (16, "superseded"), (24, "withdrawn"), (32, "withdrawn")] {
            let mut tunnel = tunnel_row();
            tunnel.operational_bitmap = bitmap;
            assert_eq!(topology_tunnel_input(&tunnel).lifecycle.as_deref(), Some(spelling));
        }
        // Strength is operational bits 9-11.
        for (bitmap, spelling) in [(0, "weak"), (1024, "normal"), (2048, "strong"), (3072, "loadBearing")] {
            let mut tunnel = tunnel_row();
            tunnel.operational_bitmap = bitmap;
            assert_eq!(topology_tunnel_input(&tunnel).strength.as_deref(), Some(spelling));
        }
    }

    #[test]
    fn tunnel_flags_from_operational_bits() {
        // (bitmap, contested, retired, endorsed)
        for (bitmap, contested, retired, endorsed) in [
            (0, false, false, false),
            (1 << 13, false, true, false),
            (1 << 14, false, false, true),
            (1 << 15, true, false, false),
        ] {
            let mut tunnel = tunnel_row();
            tunnel.operational_bitmap = bitmap;
            let input = topology_tunnel_input(&tunnel);
            assert_eq!((input.contested, input.retired, input.endorsed), (contested, retired, endorsed));
        }
    }

    #[test]
    fn off_tier_sensitivity_reads_up_to_restricted() {
        // Sensitivity is adjective bits 6-11: raw 20 is 1280, raw 50 is 3200.
        for (bitmap, spelling) in [(1280, "restricted"), (3200, "secret")] {
            let mut tunnel = tunnel_row();
            tunnel.adjective_bitmap = bitmap;
            assert_eq!(topology_tunnel_input(&tunnel).sensitivity.as_deref(), Some(spelling));
            let mut drawer = drawer_row();
            drawer.adjective_bitmap = bitmap;
            assert_eq!(topology_drawer_sensitivity(&drawer), spelling);
        }
    }

    #[test]
    fn drawer_sensitivity_spellings() {
        for (bitmap, spelling) in [(0, "normal"), (1024, "elevated"), (2048, "restricted"), (3072, "secret")] {
            let mut drawer = drawer_row();
            drawer.adjective_bitmap = bitmap;
            assert_eq!(topology_drawer_sensitivity(&drawer), spelling);
        }
    }

    #[test]
    fn tunnel_sensitivity_spellings() {
        for (bitmap, spelling) in [(0, "normal"), (1024, "elevated"), (2048, "restricted"), (3072, "secret")] {
            let mut tunnel = tunnel_row();
            tunnel.adjective_bitmap = bitmap;
            assert_eq!(topology_tunnel_input(&tunnel).sensitivity.as_deref(), Some(spelling));
        }
    }

    #[test]
    fn fact_and_lattice_edges_carry_no_tunnel_keys() {
        assert_eq!(
            topology_snapshot_edge_json(&edge("kgFact")),
            serde_json::json!({
                "source": "a", "target": "b", "edgeType": "kgFact", "weight": 0.3,
                "decayedWeight": 0.3, "createdTs": null, "tombstonedTs": null
            })
        );
        assert_eq!(
            topology_snapshot_edge_json(&edge("lattice")),
            serde_json::json!({
                "source": "a", "target": "b", "edgeType": "nmf_bond", "weight": 0.3,
                "decayedWeight": 0.3, "createdTs": null, "tombstonedTs": null
            })
        );
    }

    #[test]
    fn tunnel_edge_json_carries_all_attributes() {
        let tunnel = GraphTopologyEdge {
            weight: 1.0,
            created_ts: Some("2023-11-14T22:13:20Z".into()),
            kind: Some("covers".into()),
            lifecycle: Some("superseded".into()),
            strength: Some("strong".into()),
            contested: true,
            retired: false,
            endorsed: true,
            sensitivity: Some("elevated".into()),
            ..edge("tunnel")
        };
        assert_eq!(
            topology_snapshot_edge_json(&tunnel),
            serde_json::json!({
                "source": "a", "target": "b", "edgeType": "tunnel", "weight": 1.0,
                "decayedWeight": 1.0, "createdTs": "2023-11-14T22:13:20Z", "tombstonedTs": null,
                "kind": "covers", "lifecycle": "superseded", "strength": "strong",
                "contested": true, "retired": false, "endorsed": true, "sensitivity": "elevated"
            })
        );
    }

    pub(super) fn node(community_id: i64, sensitivity: Option<&str>) -> crate::topology_analysis::GraphTopologyNode {
        crate::topology_analysis::GraphTopologyNode {
            id: "a".into(),
            community_id,
            centrality: 0.0,
            last_active_ts: None,
            created_ts: None,
            tombstoned_ts: None,
            udc_code: None,
            sensitivity: sensitivity.map(str::to_owned),
        }
    }

    #[test]
    fn drawer_nodes_carry_sensitivity_on_the_wire() {
        for community_id in [0, -1] {
            for spelling in ["normal", "elevated", "restricted", "secret"] {
                let json = topology_snapshot_node_json(&node(community_id, Some(spelling)), None, None, None, 0);
                assert_eq!(json["communityId"], serde_json::json!(community_id));
                assert_eq!(json["sensitivity"], serde_json::json!(spelling));
            }
            let json = topology_snapshot_node_json(&node(community_id, None), None, None, None, 0);
            assert!(json.get("sensitivity").is_none());
        }
    }


    fn tunnel_fingerprint(tunnel: Tunnel) -> String {
        TopologyInputsToken::new(&[], &[tunnel], &[], &empty_tree()).fingerprint()
    }

    fn assert_tunnel_change_moves_fingerprint(change: impl Fn(&mut Tunnel)) {
        let mut changed = tunnel_row();
        change(&mut changed);
        assert_ne!(tunnel_fingerprint(tunnel_row()), tunnel_fingerprint(changed));
    }

    #[test]
    fn token_changes_when_kind_changes() {
        assert_tunnel_change_moves_fingerprint(|t| t.kind = TunnelKind::Blocks);
    }

    #[test]
    fn token_changes_when_lifecycle_changes() {
        assert_tunnel_change_moves_fingerprint(|t| t.operational_bitmap = 8);
    }

    #[test]
    fn token_changes_when_strength_changes() {
        assert_tunnel_change_moves_fingerprint(|t| t.operational_bitmap = 3072);
    }

    #[test]
    fn token_changes_when_contested_changes() {
        assert_tunnel_change_moves_fingerprint(|t| t.operational_bitmap = 1 << 15);
    }

    #[test]
    fn token_changes_when_retired_changes() {
        assert_tunnel_change_moves_fingerprint(|t| t.operational_bitmap = 1 << 13);
    }

    #[test]
    fn token_changes_when_endorsed_changes() {
        assert_tunnel_change_moves_fingerprint(|t| t.operational_bitmap = 1 << 14);
    }

    #[test]
    fn token_changes_when_sensitivity_changes() {
        assert_tunnel_change_moves_fingerprint(|t| t.adjective_bitmap = 2048);
    }

    #[test]
    fn token_changes_when_drawer_sensitivity_changes() {
        let mut secret = drawer_row();
        secret.adjective_bitmap = 3072;
        assert_ne!(
            TopologyInputsToken::new(&[drawer_row()], &[], &[], &empty_tree()).fingerprint(),
            TopologyInputsToken::new(&[secret], &[], &[], &empty_tree()).fingerprint()
        );
    }
}
