// autonomic_governor/autonomic_governor_impl.rs

use std::collections::BTreeMap;
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use genius_locus_kit::{
    default_standing_signal_specs, EstateCoordinator, EstateHandle, SchedulerCoordinatorDispatcher,
    SchedulerError, SchedulerSignalID, SchedulerSignalReport, SchedulerSignalSpec,
    SerialLaneScheduler,
};
use uuid::Uuid;
use crate::{
    DreamingDaemon, DreamingPolicyStore, EstateDreamingReader, EstateDreamingSink,
    EstateMaintenanceReader, EstateMaintenanceSink, EstatePerformanceHealthDuty, MaintenanceDaemon,
    MaintenancePolicyStore, RecallTraceRewardSource,
};
use crate::maintenance_cycle::{MaintenanceCategories, MaintenanceCycleReport};
use crate::estate_manifest_policy_store::{
    EstateManifestDreamingPolicyStore, EstateManifestMaintenancePolicyStore,
};
use crate::governor_topology_sink::GovernorTopologySink;
use crate::dreaming_state_save_gate::DreamingStateSaveGate;
use crate::dreaming_cycle::{rem_alpha_reward_window_since, DreamingError};

use super::{
    POOL_REDUCE_FILE_CAP, GraphAnalyticsHandler, GovernorReport, GovernorStop, GovernorThread,
    AutonomicGovernor,
};
use super::estate_corpus_growth_probe::EstateCorpusGrowthProbe;
use super::alpha_retrain_basis_duty::alpha_retrain_basis_duty;
use crate::recall_window_bound::recall_window_bound;
use super::system_time_to_nanos::system_time_to_nanos;
use super::load_dreaming_policy::load_dreaming_policy;
use super::tick_signals_lane::tick_signals_lane;
use super::graph_centrality_duty::graph_centrality_duty;
use super::preference_duty::preference_duty;
use super::live_drawer_count::live_drawer_count;
use super::estate_change_signature::estate_change_signature;
use super::run_graph_analytics_if_changed::run_graph_analytics_if_changed;
use super::run_signature_gated_duty::run_signature_gated_duty;
use super::topology_snapshot_duty::topology_snapshot_duty;
use super::topology_snapshot_reads::topology_snapshot_reads;
use super::topology_snapshot_window_gate::topology_snapshot_window_gate;
use super::topology_window_state::TopologyWindowState;
use super::graph_window_ms::GRAPH_WINDOW_MS;
use super::parse_tick_ms::parse_tick_ms;
use super::parse_topology_cadence_ms::parse_topology_cadence_ms;
use super::parse_pool_reduce_cadence_ms::parse_pool_reduce_cadence_ms;

/// Default preference producer cadence in milliseconds (600 000 = 10 minutes).
const DEFAULT_PREFERENCE_CADENCE_MS: u64 = 600_000;

impl AutonomicGovernor {
    /// Supply the clock used by the run loop and subsequently built maintenance cycles.
    ///
    /// Configure this before creating cycle closures or spawning the governor.
    /// Constructors default to the system clock; fixed clocks make both paths repeatable.
    pub fn with_clock(mut self, clock: Arc<dyn Fn() -> SystemTime + Send + Sync>) -> Self {
        self.clock = clock;
        self
    }

    /// Supply the caller-owned session ids for bracketing dreaming cycles.
    /// Each dreaming entry-point invocation calls this source once.
    pub fn with_session_id_source(mut self, source: Arc<dyn Fn() -> String + Send + Sync>) -> Self {
        self.session_id_source = source;
        self
    }

    /// Construct the governor wired to the live estate.
    ///
    /// - `coord`: shared coordinator — the same Arc the HTTP transport holds.
    /// - `handle`: the default estate's handle.
    ///
    /// Base tick is read from `MOOTX01_BRAIN_TICK_MS` (default 5000 ms).
    /// Topology cadence is read from `MOOTX01_TOPOLOGY_CADENCE_SECONDS` (default 300 s).
    /// No topology sink — topology snapshot writes are skipped. Use
    /// `new_with_topology_sink` when a sink is available (production mode).
    pub fn new(
        coord: Arc<Mutex<EstateCoordinator>>,
        handle: EstateHandle,
    ) -> Self {
        Self::build(coord, handle, Arc::new(AtomicBool::new(false)), None)
    }

    /// Construct with a host-injected topology sink for topology snapshot writes.
    ///
    /// The sink implements `GovernorTopologySink` — AriaMcpKit passes a
    /// `StatsStoreTopologySink` wrapping `Arc<observer_sink::StatsStore>`.
    /// NeuronKit never imports observer-sink directly; the sink is the injection
    /// seam that keeps NeuronKit free of host-layer telemetry. AriaMcpKit's
    /// `EstateHost::launch` calls it in resident HTTP mode when no pool override is set.
    pub fn new_with_topology_sink(
        coord: Arc<Mutex<EstateCoordinator>>,
        handle: EstateHandle,
        topology_sink: Option<Box<dyn GovernorTopologySink>>,
    ) -> Self {
        Self::build(coord, handle, Arc::new(AtomicBool::new(false)), topology_sink)
    }

    /// Test-support: construct with a caller-supplied stop flag, so a caller can
    /// stop the loop from outside without spawning a thread, an explicit base
    /// tick and a caller-supplied `pool_dir`/`pool_table_artifact`. Keeps
    /// run-loop tests hermetic: a tick never reads or writes the platform-default
    /// pool, and no test sets the process-global `MOOTX01_BRAIN_TICK_MS` or
    /// `LATTICE_POOL_DIR` env vars that parallel test threads would race on.
    /// Test-only.
    #[allow(clippy::too_many_arguments)]
    pub fn with_stop_flag_tick_and_pool(
        coord: Arc<Mutex<EstateCoordinator>>,
        handle: EstateHandle,
        stop_flag: Arc<AtomicBool>,
        base_tick_ms: u64,
        pool_dir: PathBuf,
        pool_table_artifact: PathBuf,
    ) -> Self {
        Self::build_inner(
            coord, handle, stop_flag, None,
            base_tick_ms, parse_topology_cadence_ms(),
            parse_pool_reduce_cadence_ms(), pool_dir, pool_table_artifact,
        )
    }

    /// Shared constructor for `new` and `new_with_topology_sink`:
    /// reads the base tick, topology cadence and pool-reduce cadence from the
    /// environment and uses the LatticeLib default pool paths. The other public
    /// constructors take some of those values as arguments and call `build_inner`.
    fn build(
        coord: Arc<Mutex<EstateCoordinator>>,
        handle: EstateHandle,
        stop_flag: Arc<AtomicBool>,
        topology_sink: Option<Box<dyn GovernorTopologySink>>,
    ) -> Self {
        let base_tick_ms = parse_tick_ms();
        let topology_cadence_ms = parse_topology_cadence_ms();
        // Pool paths use the SAME LatticeLib convention the novel-token submitter
        // writes to, so the read side (this reducer) and the write side agree.
        Self::build_inner(
            coord, handle, stop_flag, topology_sink, base_tick_ms, topology_cadence_ms,
            parse_pool_reduce_cadence_ms(), lattice_lib::default_pool_dir(),
            lattice_lib::default_table_artifact(),
        )
    }

    /// Construct with explicit pool-reduce cadence + paths — for hermetic pool
    /// tests that must not read/write the platform default pool location nor set
    /// `LATTICE_POOL_DIR` (which would race across parallel test threads).
    /// `pool_reduce_cadence_ms = 0` fires the reducer on every tick.
    #[allow(clippy::too_many_arguments)]
    pub fn new_for_testing_with_pool(
        coord: Arc<Mutex<EstateCoordinator>>,
        handle: EstateHandle,
        topology_cadence_ms: u64,
        topology_sink: Option<Box<dyn GovernorTopologySink>>,
        pool_reduce_cadence_ms: u64,
        pool_dir: PathBuf,
        pool_table_artifact: PathBuf,
    ) -> Self {
        let base_tick_ms = parse_tick_ms();
        Self::build_inner(
            coord, handle, Arc::new(AtomicBool::new(false)), topology_sink,
            base_tick_ms, topology_cadence_ms,
            pool_reduce_cadence_ms, pool_dir, pool_table_artifact,
        )
    }

    /// Innermost constructor called by all build paths after cadences are resolved.
    #[allow(clippy::too_many_arguments)]
    fn build_inner(
        coord: Arc<Mutex<EstateCoordinator>>,
        handle: EstateHandle,
        stop_flag: Arc<AtomicBool>,
        topology_sink: Option<Box<dyn GovernorTopologySink>>,
        base_tick_ms: u64,
        topology_cadence_ms: u64,
        pool_reduce_cadence_ms: u64,
        pool_dir: PathBuf,
        pool_table_artifact: PathBuf,
    ) -> Self {
        // Manifest-backed policy stores: policy and daemon cycle state persist
        // to the estate manifest through GLK `meta` / `set_meta` on the shared
        // coordinator (each call takes its lock), so a restart resumes the prior
        // run's state instead of re-discovering and re-proposing. The
        // DreamingPolicyStore / MaintenancePolicyStore traits are the seam.
        let dreaming_policy_store =
            EstateManifestDreamingPolicyStore::new(Arc::clone(&coord), handle);
        let maintenance_policy_store =
            EstateManifestMaintenancePolicyStore::new(Arc::clone(&coord), handle);
        let dreaming_policy = load_dreaming_policy(&dreaming_policy_store);
        let maintenance_policy = maintenance_policy_store.load_policy().unwrap_or_default();
        let mut dreaming = DreamingDaemon::new(dreaming_policy.clone());
        // Restore the learned trigger-mode bandit and the daemon's idempotency/
        // cycle memory if a prior run persisted them.
        if let Some(bandit) = dreaming_policy_store.load_bandit() {
            dreaming.set_bandit(bandit);
        }
        let (dreaming_state_save_gate, loaded_dreaming_state) =
            DreamingStateSaveGate::load_seeded(&dreaming_policy_store);
        if let Some(state) = loaded_dreaming_state {
            dreaming.restore_state(state);
        }
        // Daily audit timing reads go through GLK after the maintenance closure
        // releases both its coordinator and daemon guards.
        let mut maintenance = MaintenanceDaemon::new(maintenance_policy).with_duty(Box::new(
            EstatePerformanceHealthDuty::new(Arc::clone(&coord), handle),
        ));
        if let Some(state) = maintenance_policy_store.load_daemon_state() {
            maintenance.restore_state(state);
        }
        AutonomicGovernor {
            // Sanctioned outermost real-clock default; engines use the injected seam.
            clock: Arc::new(SystemTime::now),
            // Sanctioned outermost real-identity default; cycles use this injected seam.
            // Lowercase hyphenated (8-4-4-4-12), the shape of Swift's default
            // `UUID().uuidString.lowercased()` (`AutonomicGovernor.init` `sessionIDSource` default).
            session_id_source: Arc::new(|| Uuid::new_v4().hyphenated().to_string()),
            dreaming,
            maintenance: Arc::new(Mutex::new(maintenance)),
            dreaming_policy_store: Box::new(dreaming_policy_store),
            maintenance_policy_store: Box::new(maintenance_policy_store),
            dreaming_state_save_gate,
            dreaming_policy,
            coord,
            handle,
            base_tick_ms,
            stop: GovernorStop::from_flag(stop_flag),
            loop_ticks_completed: Arc::new(AtomicU64::new(0)),
            topology_sink,
            topology_cadence_ms,
            last_topology_snapshot_secs: None,
            last_topology_fingerprint: None,
            topology_window_ms: GRAPH_WINDOW_MS,
            topology_window: TopologyWindowState::default(),
            topology_fingerprint_loaded: false,
            graph_analytics_cadence_ms: GRAPH_WINDOW_MS,
            last_graph_analytics_secs: None,
            last_graph_analytics_signature: None,
            graph_analytics_handler: None,
            graph_centrality_cadence_ms: GRAPH_WINDOW_MS,
            last_graph_centrality_secs: None,
            // Preference producer cadence: fixed at 600 s, not env-tunable. The
            // cadence field exists so tests can drive it via the per-tick gate
            // exactly like graph centrality. First fire is immediate (None).
            preference_cadence_ms: DEFAULT_PREFERENCE_CADENCE_MS,
            last_preference_secs: None,
            last_centrality_signature: None,
            last_preference_drawer_count: None,
            pool_reduce_cadence_ms,
            last_pool_reduce_secs: None,
            pool_dir,
            pool_table_artifact,
            // GC sweep: 30 s (2× DrainLease TTL). First fire is immediate (None).
            // Probes dreaming + signals lease files and reclaims orphaned cur rows
            // for stale streams after a crash.
            gc_sweep_cadence_ms: 30_000,
            last_gc_sweep_secs: None,
            // Registration and each tick attempt the GLK lane mint until it
            // succeeds. Failed registrations stay pending without an active lane.
            scheduler: None,
            pending_signals: Vec::new(),
            replayed_signal_ids: BTreeMap::new(),
            // No HNSW maintenance handle until the host injects one via
            // `set_hnsw_maintenance`. The AriaMcpKit runtime injects a
            // VectorStoreHNSWAdapter after construction; tests inject
            // InMemoryHNSWGraphMaintenance. Until injected, BETA runs the
            // base EWC prune only and skips reclamation.
            hnsw_maintenance: None,
        }
    }

    /// Stop the loop. Safe to call from any thread; idempotent and non-blocking.
    ///
    /// A loop asleep between ticks wakes at once. A loop mid-tick finishes that
    /// tick first, then exits without starting another.
    pub fn stop(&self) {
        self.stop.stop();
    }

    /// A clone of this governor's stop signal. Take it before `spawn`, which
    /// consumes the governor, so the host can still stop the loop.
    pub fn stop_signal(&self) -> GovernorStop {
        self.stop.clone()
    }

    /// Shared counter of ticks the run loop has completed. Take it before `spawn`.
    ///
    /// Increments once per tick that ran to completion. A tick skipped because
    /// the before-tick hook failed does not count.
    pub fn loop_tick_counter(&self) -> Arc<AtomicU64> {
        Arc::clone(&self.loop_ticks_completed)
    }

    /// Move the governor onto a new thread and run `run_loop` there.
    ///
    /// Returns once the thread has started. The thread runs until `stop` is
    /// requested through the returned handle or its `stop_signal()`.
    pub fn spawn(self) -> io::Result<GovernorThread> {
        self.spawn_with_before_tick(|_, _| Ok(()))
    }

    /// Like `spawn`, but runs `before_tick` ahead of every tick, as
    /// `run_loop_with_before_tick` does. The hook runs on the governor thread.
    pub fn spawn_with_before_tick<F>(self, mut before_tick: F) -> io::Result<GovernorThread>
    where
        F: FnMut(&mut Self, SystemTime) -> Result<(), String> + Send + 'static,
    {
        let stop = self.stop_signal();
        let mut governor = self;
        let handle = std::thread::Builder::new()
            .name("autonomic-governor".to_string())
            .spawn(move || governor.run_loop_with_before_tick(&mut before_tick))?;
        Ok(GovernorThread {
            stop,
            handle: Some(handle),
            outcome: None,
        })
    }

    /// Inject the HNSW graph maintenance handle used by the REM-BETA duty to
    /// compact HNSW tombstones and reclaim superseded vector generations.
    ///
    /// Must be called BEFORE the first `tick` that fires REM-BETA (cadence 7 d).
    /// The AriaMcpKit runtime calls this after construction, passing a
    /// `VectorStoreHNSWAdapter` wrapping the estate's live `Arc<VectorStore>`.
    /// Tests pass `InMemoryHNSWGraphMaintenance` to record call timestamps.
    ///
    /// Mirrors the `topology_sink` host-injection pattern.
    pub fn set_hnsw_maintenance(
        &mut self,
        handle: Box<dyn crate::hnsw_graph_maintenance::HNSWGraphMaintenance + Send>,
    ) {
        self.hnsw_maintenance = Some(handle);
    }

    /// Install the host's graph-analytics handler (AriaMcpKit's per-wing
    /// Keystones + Constellation scan). The handler is called synchronously on
    /// the governor thread with no coordinator lock held and must lock the
    /// coordinator itself.
    pub fn set_graph_analytics_handler(&mut self, handler: GraphAnalyticsHandler) {
        self.graph_analytics_handler = Some(handler);
    }

    /// Override the graph-analytics cadence in milliseconds. `0` fires every tick.
    /// Resets the last-fired marker so the next tick fires immediately.
    pub fn set_graph_analytics_cadence_ms(&mut self, cadence_ms: u64) {
        self.graph_analytics_cadence_ms = cadence_ms;
        self.last_graph_analytics_secs = None;
    }

    /// Override the GC sweep cadence (milliseconds). `0` fires the sweep on every tick. Test-only knob — production
    /// uses the 30 s default. Resets the last-fired marker so the next tick fires
    /// immediately under the new cadence.
    pub fn set_gc_sweep_cadence_ms(&mut self, cadence_ms: u64) {
        self.gc_sweep_cadence_ms = cadence_ms;
        self.last_gc_sweep_secs = None;
    }

    /// Override the graph-centrality producer cadence (milliseconds). `0` fires the
    /// producer on every tick. Test-only knob — production uses the 6-hour
    /// default. Resets the last-fired marker so the next tick fires immediately
    /// under the new cadence.
    pub fn set_graph_centrality_cadence_ms(&mut self, cadence_ms: u64) {
        self.graph_centrality_cadence_ms = cadence_ms;
        self.last_graph_centrality_secs = None;
    }

    /// Override the preference producer cadence (milliseconds). `0` fires the producer on every
    /// tick. Test-only knob — production uses the 10-minute default. Resets the
    /// last-fired marker so the next tick fires immediately under the new cadence.
    pub fn set_preference_cadence_ms(&mut self, cadence_ms: u64) {
        self.preference_cadence_ms = cadence_ms;
        self.last_preference_secs = None;
    }

    // ── Standing-signal registration seam ──────────────

    /// Attempt to mint this estate's scheduler through GLK, reusing an existing lane.
    ///
    /// `SerialLaneScheduler::for_estate` selects the estate's shared encrypted
    /// SQLite queue sibling and signals drain lease, or a transient lane for a
    /// non-SQLite estate or absent storage. A queue-open error or poisoned
    /// coordinator lock is logged and leaves the scheduler absent; registrations
    /// stay pending until a later registration or governor tick retries the mint.
    /// Ticks attempt a mint only while registrations are pending.
    /// There is no transient replacement for a failed SQLite lane.
    ///
    /// The coordinator guard covers only `for_estate`. Pending specs are replayed
    /// in registration order after releasing it, with their original nanosecond
    /// timestamps so interval triggers retain their first-due windows.
    ///
    /// The governor owns the lane because its `CoordinatorDispatcher` holds the
    /// shared coordinator Arc; coordinator ownership would close a reference cycle.
    fn ensure_scheduler(&mut self) {
        if self.scheduler.is_some() {
            return;
        }
        let dispatcher =
            SchedulerCoordinatorDispatcher::new(Arc::clone(&self.coord), self.handle);
        let minted = {
            let coord = match self.coord.lock() {
                Ok(coord) => coord,
                Err(error) => {
                    drop(error);
                    eprintln!(
                        "AutonomicGovernor: signals lane not minted for estate {}: coordinator lock poisoned",
                        Uuid::from_bytes(self.handle.estate_uuid)
                    );
                    return;
                }
            };
            SerialLaneScheduler::for_estate(&coord, &self.handle, dispatcher)
        };
        let mut scheduler = match minted {
            Ok(scheduler) => scheduler,
            Err(error) => {
                eprintln!(
                    "AutonomicGovernor: signals lane not minted for estate {}: {error}",
                    Uuid::from_bytes(self.handle.estate_uuid)
                );
                return;
            }
        };
        for (caller_id, spec, registered_at_nanos) in std::mem::take(&mut self.pending_signals) {
            let lane_id = scheduler.register(spec, registered_at_nanos);
            self.replayed_signal_ids.insert(caller_id, lane_id);
        }
        self.scheduler = Some(scheduler);
    }

    /// Register on an available lane or retain the spec and timestamp under a
    /// stable caller ID. The caller attempts the lane mint before entering here.
    fn register_or_defer_signal(
        &mut self,
        spec: SchedulerSignalSpec,
        registered_at_nanos: i64,
    ) -> SchedulerSignalID {
        match self.scheduler.as_mut() {
            Some(scheduler) => scheduler.register(spec, registered_at_nanos),
            None => {
                let id = SchedulerSignalID::generate();
                self.pending_signals.push((id.clone(), spec, registered_at_nanos));
                id
            }
        }
    }

    /// Register one custom standing signal, attempting to mint the estate's lane.
    /// If minting fails, retains the spec pending under the returned caller ID.
    /// That ID remains stable when a later registration or tick replays the spec.
    /// Pending specs are excluded from status/count and cannot be fired yet.
    ///
    /// `now` is the deterministic clock the governor threads everywhere — never
    /// `SystemTime::now()` inside the engine. The scheduler stamps interval
    /// triggers' first-due window relative to this instant, including after replay.
    pub fn register_standing_signal(
        &mut self,
        spec: SchedulerSignalSpec,
        now: SystemTime,
    ) -> SchedulerSignalID {
        let now_nanos = system_time_to_nanos(now);
        self.ensure_scheduler();
        self.register_or_defer_signal(spec, now_nanos)
    }

    /// Remove a pending or active standing signal without minting a scheduler.
    /// A pending spec removed here cannot be replayed when the lane opens.
    pub fn unregister_standing_signal(&mut self, id: &SchedulerSignalID) -> bool {
        if let Some(index) = self.pending_signals.iter().position(|(pending_id, _, _)| pending_id == id) {
            self.pending_signals.remove(index);
            return true;
        }
        let lane_id = self.replayed_signal_ids.remove(id).unwrap_or_else(|| id.clone());
        self.scheduler.as_mut().is_some_and(|scheduler| scheduler.unregister(&lane_id))
    }

    /// Register the default standing signals against this estate's scheduler:
    /// six always-on signals plus up to eight preference-gated signals whose
    /// live cycle closures are supplied. The resident-daemon bootstrap calls
    /// this.
    ///
    /// Requires a `VectorStore` registered for this estate (the
    /// `VectorSimilaritySignal` queries real row embeddings on each fire). Reads
    /// it from the live coordinator via `EstateCoordinator::vector_store_for`.
    /// When no store is registered, returns an error so the caller can log-and-skip
    /// without fabricating a throwaway store.
    ///
    /// `hunt_cycle` and `anomaly_cycle` each take:
    ///
    /// - `Some(f)` → the live spec factory is used (`ContradictionScoutSignal::spec`
    ///   or `AnomalySweepSignal::spec`). The resident supplies both closures
    ///   from `estate_host.rs`: the hunt closure runs `hunt_contradictions`
    ///   synchronously on each hourly fire; the anomaly closure only enqueues
    ///   `DutyKind::AnomalySweep`, and the anomaly worker scores owed rooms
    ///   off the tick.
    /// - `None` → the no-op `default_spec()` is used. Correct for test
    ///   registration contexts and non-resident callers.
    ///
    /// `span_encode_cycle`: the resident's live closure enqueues
    /// `DutyKind::SpanEncode` on each fire, and the span worker runs one
    /// bounded batch off the tick (contract sheet §10); `None` registers the
    /// no-op default spec.
    ///
    /// `fact_extraction_cycle` is the matching injection seam for one bounded
    /// distilled-fact batch. `None` still registers
    /// `FactExtractionSignal::default_spec()`: its cycle returns `Ok(0)`, so
    /// each fire emits the zero-source completion diagnostic
    /// (`fact-extraction.complete`). The signal is never omitted.
    ///
    /// `consolidation_cycle` and `contradiction_sweep_cycle` are two of the
    /// preference-gated seams: `Some(f)` registers the live
    /// `ConsolidationSignal::spec` / `ContradictionSweepSignal::spec`; `None`
    /// registers nothing for that signal. The resident passes `None` when
    /// the estate's `consolidation` / `contradiction_sweep` preference is
    /// `Off`, so an opted-out estate carries no such signal.
    ///
    /// `maintenance_cycle`, `decay_cycle` and `by_reference_cycle` are the
    /// maintenance-family seams, gated together on the `maintenance`
    /// preference. The resident builds them from
    /// `maintenance_tombstone_cycle` / `maintenance_decay_cycle` /
    /// `maintenance_by_reference_cycle` on this governor, so each signal
    /// runs one category of this governor's own maintenance engine.
    ///
    /// `fold_cycle`, `training_cycle` and `tournament_cycle` are the
    /// adaptive-recall seams (temporal-causality-fold, training-daemon,
    /// end-of-day-tournament), gated together on the `adaptive_recall`
    /// preference. The resident builds them over
    /// `EstateCoordinator::run_temporal_causality_fold`,
    /// `EstateCoordinator::run_training_tick` and
    /// `EstateCoordinator::end_of_day_tournament`; `None` registers nothing.
    ///
    /// Returns `(name, SchedulerSignalID)` pairs in registration order. If the
    /// lane mint fails, all specs remain pending under these stable caller IDs
    /// until a later registration or tick replays them. Pending specs do not
    /// appear in status/count. Missing VectorStore or a poisoned coordinator
    /// lock while reading it still returns `Err` before specs are constructed.
    /// `model_id` names the embedding model the caller passes in.
    pub fn register_default_standing_signals(
        &mut self,
        model_id: impl Into<String>,
        now: SystemTime,
        hunt_cycle: Option<Arc<dyn Fn() -> Result<(usize, usize), String> + Send + Sync>>,
        anomaly_cycle: Option<Arc<dyn Fn() -> Result<i64, String> + Send + Sync>>,
        span_encode_cycle: Option<Arc<dyn Fn() -> Result<i64, String> + Send + Sync>>,
        fact_extraction_cycle: Option<Arc<dyn Fn() -> Result<i64, String> + Send + Sync>>,
        consolidation_cycle: Option<
            Arc<
                dyn Fn() -> Result<
                        genius_locus_kit::brain::consolidation_cycle::ConsolidationSweepReport,
                        String,
                    > + Send
                    + Sync,
            >,
        >,
        contradiction_sweep_cycle: Option<
            Arc<
                dyn Fn() -> Result<
                        genius_locus_kit::brain::conflict_projection_sweep::ConflictTunnelProposalReport,
                        String,
                    > + Send
                    + Sync,
            >,
        >,
        maintenance_cycle: Option<Arc<dyn Fn() -> Result<i64, String> + Send + Sync>>,
        decay_cycle: Option<Arc<dyn Fn() -> Result<i64, String> + Send + Sync>>,
        by_reference_cycle: Option<Arc<dyn Fn() -> Result<i64, String> + Send + Sync>>,
        fold_cycle: Option<Arc<dyn Fn() -> Result<(), String> + Send + Sync>>,
        training_cycle: Option<Arc<dyn Fn() -> Result<String, String> + Send + Sync>>,
        tournament_cycle: Option<
            Arc<
                dyn Fn() -> Result<
                        genius_locus_kit::brain::end_of_day_tournament::TournamentReport,
                        String,
                    > + Send
                    + Sync,
            >,
        >,
    ) -> Result<Vec<(String, SchedulerSignalID)>, String> {
        // Read the live VectorStore. No fabricated fallback store — a missing store means "skip registration",
        // surfaced to the caller as an error string to log. The Corpus (when
        // registered) supplies the drawer-keyed corpus lane; its index state
        // accompanies it to filter tombstoned probes and neighbours.
        let (vector_store, corpus, index_state) = {
            let coord = self
                .coord
                .lock()
                .map_err(|e| format!("coordinator lock poisoned: {e}"))?;
            (
                coord.vector_store_for(&self.handle),
                coord.corpus_for(&self.handle),
                coord.corpus_index_state_for(&self.handle),
            )
        };
        let Some(vector_store) = vector_store else {
            return Err(format!(
                "no VectorStore registered for estate {} — standing signals not registered",
                Uuid::from_bytes(self.handle.estate_uuid)
            ));
        };

        let model_id = model_id.into();
        let specs = default_standing_signal_specs(
            vector_store, model_id, corpus, index_state, hunt_cycle, anomaly_cycle,
            span_encode_cycle, fact_extraction_cycle, consolidation_cycle,
            contradiction_sweep_cycle, maintenance_cycle, decay_cycle,
            by_reference_cycle, fold_cycle, training_cycle, tournament_cycle);
        let now_nanos = system_time_to_nanos(now);
        self.ensure_scheduler();
        let mut registered = Vec::with_capacity(specs.len());
        for spec in specs {
            let name = spec.name.clone();
            let id = self.register_or_defer_signal(spec, now_nanos);
            registered.push((name, id));
        }
        Ok(registered)
    }

    /// Build a standing-signal cycle that runs one category of this
    /// governor's maintenance engine and returns that category's candidate
    /// count. Each fire locks the coordinator to build the reader snapshot,
    /// then the engine writes proposals, the diary entry and enrichment flips
    /// through `EstateMaintenanceSink` over that same guard (GLK writes;
    /// audit-integrity and by-reference-drift proposals go through GLK
    /// `propose_system_state`), and reads the governor's injected clock once per fire. Reader, sink and engine share that instant.
    /// The closure retains the clock configured when it is built. A failed
    /// scan read and sink write errors surface as the cycle's `Err`, which the
    /// signal reports as a diagnostic; a failed scan takes no health duty.
    fn maintenance_category_cycle(
        &self,
        categories: MaintenanceCategories,
        count: fn(&MaintenanceCycleReport) -> usize,
    ) -> Arc<dyn Fn() -> Result<i64, String> + Send + Sync> {
        let maintenance = Arc::clone(&self.maintenance);
        let coord = Arc::clone(&self.coord);
        let handle = self.handle;
        let clock = Arc::clone(&self.clock);
        Arc::new(move || {
            let now_epoch_secs = clock()
                .duration_since(UNIX_EPOCH)
                .unwrap_or(Duration::ZERO)
                .as_secs_f64();
            let now_millis = substrate_types::epoch_millis::epoch_millis_from_secs(now_epoch_secs);
            let (report, pending, write_errors) = {
                let coordinator = coord.lock()
                    .map_err(|e| format!("coordinator lock poisoned: {e}"))?;
                let mut daemon = maintenance.lock()
                    .map_err(|e| format!("maintenance lock poisoned: {e}"))?;
                let reader = EstateMaintenanceReader::new(&coordinator, &handle, now_millis);
                let mut sink = EstateMaintenanceSink::new(&coordinator, handle, now_millis);
                let report = daemon.run_cycle_scoped(now_epoch_secs, &reader, &mut sink, categories)
                    .map_err(|e| format!("maintenance scan failed: {e:?}"))?;
                let pending = if report.health_duty_due {
                    daemon.take_due_health_duty(now_epoch_secs)
                } else { None };
                (report, pending, sink.write_errors)
            };
            // No coordinator acquisition while holding the maintenance mutex.
            if let Some(mut pending) = pending {
                let watermark = pending.run();
                maintenance.lock()
                    .map_err(|e| format!("maintenance lock poisoned: {e}"))?
                    .complete_health_duty(pending, watermark);
            }
            if !write_errors.is_empty() {
                return Err(format!("maintenance sink write errors: {write_errors:?}"));
            }
            Ok(count(&report) as i64)
        })
    }

    /// Tombstone-category cycle for the `maintenance-daemon` signal; returns
    /// the tombstone-candidate count.
    pub fn maintenance_tombstone_cycle(
        &self,
    ) -> Arc<dyn Fn() -> Result<i64, String> + Send + Sync> {
        self.maintenance_category_cycle(MaintenanceCategories::TOMBSTONE, |r| r.tombstone_candidates)
    }

    /// Decay-category cycle for the `decay-sweep` signal; returns the
    /// decay-candidate count.
    pub fn maintenance_decay_cycle(
        &self,
    ) -> Arc<dyn Fn() -> Result<i64, String> + Send + Sync> {
        self.maintenance_category_cycle(MaintenanceCategories::DECAY, |r| r.decay_candidates)
    }

    /// By-reference-category cycle for the `by-reference-validity` signal;
    /// returns the drift count.
    pub fn maintenance_by_reference_cycle(
        &self,
    ) -> Arc<dyn Fn() -> Result<i64, String> + Send + Sync> {
        self.maintenance_category_cycle(MaintenanceCategories::BY_REFERENCE, |r| r.by_reference_drifts)
    }

    /// Snapshot of active signals sorted by their stable caller IDs. Pending
    /// registrations are excluded; an absent lane returns an empty Vec.
    pub fn signal_status(&self) -> Vec<SchedulerSignalReport> {
        let mut reports = self.scheduler
            .as_ref()
            .map(|s| s.report())
            .unwrap_or_default();
        for report in &mut reports {
            if let Some((caller_id, _)) = self.replayed_signal_ids
                .iter()
                .find(|(_, lane_id)| *lane_id == &report.signal_id)
            {
                report.signal_id = caller_id.clone();
            }
        }
        // GLK sorts by lane ID; translation changes that order for replayed specs.
        reports.sort_by(|a, b| a.signal_id.cmp(&b.signal_id));
        reports
    }

    /// Number of active standing signals on this estate's scheduler, excluding
    /// pending registrations. Zero when no scheduler has been minted.
    pub fn open_signal_count(&self) -> usize {
        self.scheduler.as_ref().map(|s| s.open_signal_count()).unwrap_or(0)
    }

    /// Fire an event/condition-trigger signal by its stable caller ID. Returns
    /// `SignalNotRegistered` for pending or unknown IDs without minting a lane.
    pub fn signal_request_fire(
        &mut self,
        id: &SchedulerSignalID,
        now: SystemTime,
    ) -> Result<(), SchedulerError> {
        let now_nanos = system_time_to_nanos(now);
        let lane_id = self.replayed_signal_ids.get(id).unwrap_or(id);
        match self.scheduler.as_mut() {
            Some(scheduler) => scheduler.request_fire(lane_id, now_nanos),
            None => Err(SchedulerError::SignalNotRegistered(id.clone())),
        }
    }

    /// Run the governor loop until `stop()` is called.
    ///
    /// Each iteration:
    ///   1. Reads the clock once and passes it to `tick(now)`.
    ///   2. Calls `tick(now)` — dreaming + maintenance, errors logged.
    ///   3. Sleeps the base tick, waking early if stop is requested.
    ///
    /// The stop check happens at the top of each iteration, so a stop never
    /// interrupts a tick. Logs start/stop to stderr.
    pub fn run_loop(&mut self) {
        self.run_loop_with_before_tick(|_, _| Ok(()));
    }

    /// Run with a host-owned preference reconciliation step before each tick.
    /// The hook shares the injected tick time and may register/unregister signals.
    /// A failed reconciliation skips the tick, so stale authorization cannot fire.
    pub fn run_loop_with_before_tick(
        &mut self,
        mut before_tick: impl FnMut(&mut Self, SystemTime) -> Result<(), String>,
    ) {
        eprintln!("AutonomicGovernor started (base tick {}ms)", self.base_tick_ms);
        while !self.stop.is_stopped() {
            // Read the injected clock once per tick for the hook and daemons.
            // Maintenance-category closures use a clone of this clock source,
            // reading it once per scheduler fire rather than sharing the tick instant.
            let now = (self.clock)();
            match before_tick(self, now) {
                Ok(()) => {
                    self.tick(now);
                    self.loop_ticks_completed.fetch_add(1, Ordering::SeqCst);
                }
                Err(error) => eprintln!("AutonomicGovernor: preference reconciliation failed: {error}"),
            }
            // Sleeps the base tick, but returns as soon as stop is requested. The
            // next iteration's check then ends the loop without a further tick.
            self.stop.wait_timeout(Duration::from_millis(self.base_tick_ms));
        }
        eprintln!("AutonomicGovernor stopped");
    }

    /// Return the dreaming daemon's current trigger mode. Exposed for deterministic
    /// tests that need to observe the bandit-selected mode after a cycle and
    /// conditionally assert on dreaming behavior.
    pub fn dreaming_trigger_mode(&self) -> crate::solver_bandit::DreamingTriggerMode {
        self.dreaming.trigger_mode
    }

    /// One governor iteration with an injected `now: SystemTime`. Each daemon
    /// self-gates on its own interval; errors are logged and the loop
    /// continues. Exposed for deterministic tests (no wall-clock sleeps).
    /// Taking `SystemTime` rather than `f64` is the prerequisite for the resident
    /// daemon to host-pump the Brain (ARIA_MCP_SPEC §17.1).
    ///
    /// Per-tick flow:
    ///   1. Lock coordinator; build each due dreaming reader.
    ///   2. Run the dreaming pumps with error isolation; release the lock.
    ///   3. Drive the standing-signal scheduler (the maintenance engine runs
    ///      there, one category per maintenance-family signal).
    ///   4. Run the cadence-gated duties (topology, centrality, pool, GC).
    pub fn tick(&mut self, now: SystemTime) -> GovernorReport {
        let now_epoch_secs = now
            .duration_since(UNIX_EPOCH)
            .unwrap_or(Duration::ZERO)
            .as_secs_f64();
        let now_millis = substrate_types::epoch_millis::epoch_millis_from_secs(now_epoch_secs);
        let now_str = recall_window_bound(now_epoch_secs);
        // Dreaming, training and growth pumps use epoch seconds (`now_epoch_secs`);
        // estate sinks take epoch milliseconds (`now_millis`). The standing-signal
        // scheduler uses integer nanoseconds.
        let now_nanos = system_time_to_nanos(now);

        let since_str = recall_window_bound(
            rem_alpha_reward_window_since(&self.dreaming_policy, now_epoch_secs).max(0.0),
        );

        // The coordinator lock is held for the entire pump cycle: both
        // EstateDreamingReader and EstateMaintenanceReader borrow the coordinator
        // by reference (demand-read adapters, not owned snapshots), so they cannot
        // outlive the MutexGuard.
        let mut theta_retrain_pending: Option<Option<i64>> = None;
        let mut theta_scoped_maintenance_pending = false;
        // Declared outside the coordinator lock block so it survives into the
        // GovernorReport construction below. Set to true inside the BETA arm
        // when a maintenance handle is present and BETA fires this tick.
        let mut hnsw_reclaim_fired = false;
        // Cycle count before the standing-signal drive: a maintenance-family
        // signal firing this tick advances it, which is the persist trigger
        // for the engine's idempotency/cycle memory below.
        let maintenance_cycles_before = self
            .maintenance
            .lock()
            .map(|d| d.daemon_state().cycle_count)
            .unwrap_or_default();
        let dreaming_fired = {
            let coord = self.coord.lock().expect("AutonomicGovernor: coordinator lock poisoned");

            // ── Dreaming — REM dispatch table ──────────
            // Iterate the shared REM dispatch table so all four cadences are driven
            // uniformly. Each entry's due-check self-gates; the governor builds the
            // appropriate reader snapshot only when the cycle is actually due.
            //
            // ALPHA gate: the timer is due and the dreaming queue is non-empty.
            //   Building the EstateDreamingReader snapshot (recall traces, tunnels,
            //   drain) is expensive — skip it on ticks where the interval has not
            //   elapsed or the queue is empty. Idle ticks
            //   cost nothing.
            // THETA gate: cadence-gated (24 h). Builds its own reader with the 24 h
            //   window (since = now − 86400 s). Run after ALPHA so a fresh THETA
            //   sees the updated co-recall counts ALPHA may have bumped this tick.
            // BETA: cadence-gated. Runs the EWC prune, plus HNSW reclamation when a
            //   maintenance handle is installed. Builds no reader.
            // OMEGA: cadence-gated. Builds its own reader over the 14-day window.
            let mut dreaming_fired = false;

            // REM-ALPHA: read pending count once; drives both the timer path and
            // the event path. None = queue not mounted (skip); 0 = empty (skip).
            let alpha_pending = coord.dreaming_queue_pending_count_for_gate(&self.handle);

            // Snapshot trigger mode BEFORE calling pump(). The bandit re-selects
            // trigger_mode at the end of every cycle (run_cycle step 8), so by the
            // time the event gate runs, self.dreaming.trigger_mode reflects the
            // POST-pump selection. The event gate must use the PRE-pump mode — the
            // mode that was active when this tick started — so that a .timer estate
            // does not accidentally fire pump_on_event after the bandit transitions
            // it to .event or .hybrid mid-tick.
            let trigger_mode_at_tick_start = self.dreaming.trigger_mode;

            // Timer gate: drives the standard ALPHA cycle for .timer and .hybrid modes.
            if self.dreaming.timer_due(now_epoch_secs) {
                if alpha_pending.map_or(false, |n| n > 0) {
                    match EstateDreamingReader::new(&coord, &self.handle, &since_str, &now_str, now_epoch_secs) {
                        Err(e) => {
                            eprintln!("AutonomicGovernor: REM-ALPHA reader error: {e:?}");
                        }
                        Ok(reader) => {
                            let mut sink = EstateDreamingSink::new(&coord, self.handle.clone(), now_millis);
                            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                self.dreaming.pump(now_epoch_secs, &(self.session_id_source)(), &reader, &RecallTraceRewardSource, &mut sink)
                            })) {
                                Ok(result) => {
                                    if result.is_some() {
                                        dreaming_fired = true;
                                    }
                                    if !sink.write_errors.is_empty() {
                                        eprintln!("AutonomicGovernor: REM-ALPHA sink errors: {:?}", sink.write_errors);
                                    }
                                }
                                Err(e) => {
                                    eprintln!("AutonomicGovernor: REM-ALPHA pump panic: {:?}", e);
                                }
                            }
                        }
                    }
                }
                // else: None (not mounted) or Some(0) (empty) — no-op; idle ticks cost nothing.
            }

            // Event gate: drives pump_on_event for .event and .hybrid trigger modes
            // on every tick, independent of the timer cadence. pump_on_event also
            // self-gates on .timer (returns None immediately), but we guard on the
            // PRE-pump snapshot here to prevent a mode-transition race: if the timer
            // gate ran pump() and the bandit re-selected a non-timer mode, using
            // self.dreaming.trigger_mode (post-pump) would incorrectly fire the event
            // path on a tick that started as .timer mode. The snapshot ensures the
            // event path only activates when the mode was already .event or .hybrid
            // at tick-start.
            if trigger_mode_at_tick_start != crate::solver_bandit::DreamingTriggerMode::Timer
                && alpha_pending.map_or(false, |n| n > 0)
            {
                if let Some(observation_count) = alpha_pending {
                    match EstateDreamingReader::new(&coord, &self.handle, &since_str, &now_str, now_epoch_secs) {
                        Err(e) => {
                            eprintln!("AutonomicGovernor: REM-ALPHA event reader error: {e:?}");
                        }
                        Ok(reader) => {
                            let mut sink = EstateDreamingSink::new(&coord, self.handle.clone(), now_millis);
                            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                self.dreaming.pump_on_event(observation_count as i64, now_epoch_secs, &(self.session_id_source)(), &reader, &RecallTraceRewardSource, &mut sink)
                            })) {
                                Ok(result) => {
                                    if result.is_some() {
                                        dreaming_fired = true;
                                    }
                                    if !sink.write_errors.is_empty() {
                                        eprintln!("AutonomicGovernor: REM-ALPHA event sink errors: {:?}", sink.write_errors);
                                    }
                                }
                                Err(e) => {
                                    eprintln!("AutonomicGovernor: REM-ALPHA pump_on_event panic: {:?}", e);
                                }
                            }
                        }
                    }
                }
            }

            // REM-THETA: daily consolidation — cadence-gated, 24 h window.
            if self.dreaming.theta_due(now_epoch_secs) {
                // Build a fresh reader with the 24 h window (distinct from the
                // ALPHA window). The `since_str` for THETA is now − 86400 s.
                let theta_since_str =
                    recall_window_bound((now_epoch_secs - DreamingDaemon::THETA_CADENCE_SECS as f64).max(0.0));
                match EstateDreamingReader::new(&coord, &self.handle, &theta_since_str, &now_str, now_epoch_secs) {
                    Err(e) => {
                        eprintln!("AutonomicGovernor: REM-THETA reader error: {e:?}");
                    }
                    Ok(reader) => {
                        let mut sink = EstateDreamingSink::new(&coord, self.handle.clone(), now_millis);
                        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            self.dreaming.run_theta_cycle(now_epoch_secs, &reader, &mut sink)
                        })) {
                            Ok(result) => {
                                if result.is_some() {
                                    dreaming_fired = true;
                                }
                                if !sink.write_errors.is_empty() {
                                    eprintln!("AutonomicGovernor: REM-THETA sink errors: {:?}", sink.write_errors);
                                }
                                // Scope debt is checked even when estate vocabulary is stable.
                                theta_scoped_maintenance_pending = true;
                                if let Some(corpus) = coord.corpus_for(&self.handle) {
                                    match i64::try_from(corpus.maintained_vocab_anchor()) {
                                        Ok(live_vocab) => {
                                            if self.dreaming.theta_retrain_warranted(live_vocab) {
                                                theta_retrain_pending = Some(Some(live_vocab));
                                            } else {
                                                self.dreaming
                                                    .report_theta_retrain_skipped(live_vocab, now_epoch_secs);
                                            }
                                        }
                                        Err(error) => {
                                            eprintln!(
                                                "AutonomicGovernor: REM-THETA vocab anchor out of i64 range: {error}; retraining without a baseline"
                                            );
                                            theta_retrain_pending = Some(None);
                                        }
                                    }
                                }
                            }
                            Err(e) => {
                                eprintln!("AutonomicGovernor: REM-THETA cycle panic: {:?}", e);
                            }
                        }
                    }
                }
            }

            // REM-BETA: weekly prune/GC — EWC prune + HNSW compaction +
            // vector-generation reclamation.
            //
            // `run_beta_cycle_with_hnsw` extends the base EWC prune (which runs
            // regardless of the handle) with two weekly storage-GC duties when a
            // maintenance handle is present:
            //   1. compact_float_index_tombstones — HNSW cache locality GC.
            //   2. reclaim_superseded_generations — delete vector rows that were
            //      left 'pending-reclaim' after a shadow-swap publish.
            //
            // Both are non-fatal on failure — the base prune still completes.
            //
            // The handle is temporarily taken from `self.hnsw_maintenance` to avoid
            // a double-borrow of `self` (the BETA cycle call needs &mut self.dreaming
            // while the handle lives in self.hnsw_maintenance). `take()` leaves the
            // field `None` for the duration and it is restored immediately after.
            //
            // `hnsw_reclaim_fired` is set to true when BETA fires AND a maintenance
            // handle is installed — the discriminating flag the production-wiring
            // test (packages/kits/AriaMcpKit/rust/tests/shadow_reclaim_duty_tests.rs)
            // uses to verify the full duty path. Mirrors Swift `hnswReclaimFired`.
            // Declared above the lock block so it survives into GovernorReport.
            if self.dreaming.beta_due(now_epoch_secs) {
                let mut taken = self.hnsw_maintenance.take();
                hnsw_reclaim_fired = taken.is_some();
                self.dreaming.run_beta_cycle_with_hnsw(now_epoch_secs, taken.as_mut());
                self.hnsw_maintenance = taken;
            }

            // REM-OMEGA: biweekly retire.
            // Reader built with the full OMEGA window (14 days) so dreamed-active
            // tunnels and recall-trace traces for reinforcement-checking are
            // snapshotted at the correct window boundary. Pattern mirrors THETA.
            if self.dreaming.omega_due(now_epoch_secs) {
                let omega_since_str =
                    recall_window_bound((now_epoch_secs - DreamingDaemon::OMEGA_CADENCE_SECS as f64).max(0.0));
                match EstateDreamingReader::new(
                    &coord,
                    &self.handle,
                    &omega_since_str,
                    &now_str,
                    now_epoch_secs,
                ) {
                    Err(e) => {
                        eprintln!(
                            "AutonomicGovernor: REM-OMEGA reader error: {e:?}"
                        );
                    }
                    Ok(reader) => {
                        let mut sink =
                            EstateDreamingSink::new(&coord, self.handle.clone(), now_millis);
                        match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| {
                                self.dreaming.run_omega_cycle(
                                    now_epoch_secs,
                                    &reader,
                                    &mut sink,
                                )
                            }),
                        ) {
                            Ok(result) => {
                                if result.is_some() {
                                    dreaming_fired = true;
                                }
                                if !sink.write_errors.is_empty() {
                                    eprintln!(
                                        "AutonomicGovernor: REM-OMEGA sink errors: {:?}",
                                        sink.write_errors
                                    );
                                }
                            }
                            Err(e) => {
                                eprintln!(
                                    "AutonomicGovernor: REM-OMEGA cycle panic: {:?}",
                                    e
                                );
                            }
                        }
                    }
                }
            }

            // The encode queue is drained by the Corpus's own background worker
            // (CorpusKit owns the ingest pipeline; corpus_ingest_queue.rs spawns a
            // poll worker at mount_ingest_queue). The governor does not pump it, so
            // the drain runs near-realtime independent of this tick. The tick reports
            // only dreaming.
            //
            // Coordinator lock released here (end of block).
            dreaming_fired
        };

        if theta_scoped_maintenance_pending && genius_locus_kit::scoped_lsa::WING_LSA_ENABLED {
            match self.coord.lock() {
                Ok(coord) => match coord.maintain_scoped_lsa(&self.handle, now_millis) {
                    Ok(true) => {},
                    Ok(false) => {
                        eprintln!("AutonomicGovernor: THETA scoped basis incomplete; debt retained");
                        self.dreaming.report_scoped_basis_degraded(now_epoch_secs);
                    }
                    Err(error) => self.dreaming.report_dream_error("scoped_basis", &format!("{error:?}"), now_epoch_secs),
                },
                Err(_) => self.dreaming.report_dream_error("scoped_basis", &DreamingError::CoordinatorPoisoned, now_epoch_secs),
            }
        }
        if let Some(live_vocab) = theta_retrain_pending {
            self.theta_retrain_basis_duty(live_vocab, now_millis, now_epoch_secs);
        }

        if dreaming_fired {
            let corpus = self
                .coord
                .lock()
                .ok()
                .and_then(|coord| coord.corpus_for(&self.handle));
            if let Some(corpus) = corpus {
                let duty_coord = Arc::clone(&self.coord);
                let duty_handle = self.handle.clone();
                let scope_coord = Arc::clone(&self.coord);
                let scope_handle = self.handle.clone();
                let mut probe = EstateCorpusGrowthProbe {
                    maintain_scopes: Box::new(move |now_secs| {
                        if !genius_locus_kit::scoped_lsa::WING_LSA_ENABLED { return Ok(true); }
                        let now_millis = substrate_types::epoch_millis::epoch_millis_from_secs(now_secs);
                        let coord = scope_coord.lock().map_err(|_| DreamingError::CoordinatorPoisoned)?;
                        coord.maintain_scoped_lsa(&scope_handle, now_millis)
                            .map_err(|error| DreamingError::OperationFailed(format!("{error:?}")))
                    }),
                    vocab_anchor: Box::new(move || {
                        i64::try_from(corpus.maintained_vocab_anchor())
                            .map_err(|error| DreamingError::OperationFailed(error.to_string()))
                    }),
                    reindex: alpha_retrain_basis_duty(duty_coord, duty_handle),
                };
                self.dreaming
                    .check_corpus_growth(now_epoch_secs, &mut probe);
            }
        }

        // ── Persist daemon cycle state ──────────────────────
        // After the coordinator lock is released, persist each daemon's
        // idempotency/cycle memory IF any dreaming cycle ran this tick, so a
        // restart resumes from here. "Ran" includes an ALPHA cycle
        // (dreaming_fired=true), THETA/BETA/OMEGA which mutate last-run timestamps
        // even when returning None (no proposals). The manifest-backed store writes
        // through GLK `set_meta` and takes the coordinator lock for each save; the
        // pump block has released it by here.
        //
        // `dreaming_any_ran` is true when ANY table entry ran this tick. This is
        // broader than `dreaming_fired` (ALPHA-only) because THETA/BETA/OMEGA
        // advance their last-run timestamps regardless of whether proposals were
        // emitted — those timestamps must be persisted immediately so cadence gates
        // are correct after a restart.
        //
        // The bandit is saved on every such tick. The cycle state goes through
        // `dreaming_state_save_gate`: a state equal to the last counted save (or
        // to the one loaded at construction) is skipped, and a write that does
        // not read back is retried on the next tick that runs a cycle.
        let dreaming_any_ran = dreaming_fired
            || self.dreaming.last_run_epoch_secs("theta") == Some(now_epoch_secs)
            || self.dreaming.last_run_epoch_secs("beta") == Some(now_epoch_secs)
            || self.dreaming.last_run_epoch_secs("omega") == Some(now_epoch_secs);
        if dreaming_any_ran {
            // Persist the re-selected bandit posterior + cycle state (the cycle
            // observed reward and re-selected the trigger mode).
            self.dreaming_policy_store
                .save_bandit(self.dreaming.current_bandit());
            self.dreaming_state_save_gate.save_if_changed(
                &mut *self.dreaming_policy_store,
                self.dreaming.daemon_state(),
            );
        }

        // ── Standing signals ───────────────────────────────────────────────
        //
        // Advance this estate's standing-signal scheduler at the injected `now`.
        // Runs after dreaming + maintenance each iteration.
        //
        // Retry a mint only while registrations are pending. An unregistered
        // governor has no signals lane to tick or sweep. All coordinator guards
        // above have been released: GLK takes the estate by reference only during
        // the mint, and replay finishes before this tick drives the lane. A spec
        // whose interval elapsed while pending can therefore fire on this tick.
        // Failure leaves the lane absent and signals_ticked false, without a
        // transient replacement for a failed SQLite queue. A refused tick is
        // logged and leaves signals_ticked false.
        //
        // Determinism: the scheduler engine takes `now` (as nanoseconds) — never
        // reads its own clock — so the same input sequence drains the same
        // emission order regardless of wall-clock (the conformance contract).
        // Feed the scheduler nanoseconds derived from the SAME `now` the
        // registration seam uses (`system_time_to_nanos`), so the registration
        // stamp and the tick stamp share one time scale exactly — no sub-second
        // drift between `register`'s `last_run_at` and `tick`'s due comparison.
        if !self.pending_signals.is_empty() {
            self.ensure_scheduler();
        }
        let signals_ticked = tick_signals_lane(self.scheduler.as_mut(), now_nanos);
        // The maintenance engine runs inside the signal drive above (one
        // category per maintenance-family signal). Persist its idempotency/
        // cycle memory when a fire advanced it this tick.
        // The state is taken under the maintenance guard and saved after it is
        // released: the save locks the coordinator, so no maintenance ->
        // coordinator lock order exists.
        let maintenance_state = self.maintenance.lock().ok().map(|daemon| daemon.daemon_state());
        if let Some(state) = maintenance_state {
            if state.cycle_count != maintenance_cycles_before {
                self.maintenance_policy_store.save_daemon_state(state);
            }
        }

        let graph_analytics_fired = run_signature_gated_duty(
            "graph analytics error",
            now_epoch_secs,
            self.graph_analytics_cadence_ms,
            &mut self.last_graph_analytics_secs,
            || Some(estate_change_signature(&self.coord, &self.handle)),
            |signature| {
                if let Some(handler) = self.graph_analytics_handler.as_mut() {
                    run_graph_analytics_if_changed(
                        &self.coord,
                        &self.handle,
                        handler,
                        &mut self.last_graph_analytics_signature,
                        signature,
                        now,
                    );
                }
            },
        );

        let estate_id = Uuid::from_bytes(self.handle.estate_uuid).to_string().to_uppercase();
        let topology_snapshot_fired = run_signature_gated_duty(
            "topology change signature failed",
            now_epoch_secs,
            self.topology_cadence_ms,
            &mut self.last_topology_snapshot_secs,
            || {
                let sink = self.topology_sink.as_ref()?;
                if !sink.is_monitoring_enabled() {
                    return None;
                }
                Some(
                    estate_change_signature(&self.coord, &self.handle)
                        .map_err(|e| format!("estate {estate_id}: {e}")),
                )
            },
            |current| {
                let Some(sink) = self.topology_sink.as_ref() else {
                    return;
                };
                if !self.topology_fingerprint_loaded {
                    self.topology_fingerprint_loaded = true;
                    if self.last_topology_fingerprint.is_none() {
                        self.last_topology_fingerprint = sink.load_topology_fingerprint(&estate_id);
                    }
                }
                let coord = &self.coord;
                let handle = &self.handle;
                self.last_topology_fingerprint = topology_snapshot_window_gate(
                    now_epoch_secs,
                    self.topology_window_ms,
                    self.last_topology_fingerprint.take(),
                    &mut self.topology_window,
                    current,
                    || topology_snapshot_reads(coord, handle, &estate_id),
                    |rows, prev| topology_snapshot_duty(
                        &estate_id, now_epoch_secs, sink.as_ref(), coord, handle, rows, prev,
                    ),
                );
            },
        );

        let graph_centrality_fired = run_signature_gated_duty(
            "graph-centrality producer error",
            now_epoch_secs,
            self.graph_centrality_cadence_ms,
            &mut self.last_graph_centrality_secs,
            || {
                Some(estate_change_signature(&self.coord, &self.handle).map_err(|e| {
                    format!("estate {:?}: {e}", Uuid::from_bytes(self.handle.estate_uuid))
                }))
            },
            |signature| {
                if self.last_centrality_signature.as_deref() == Some(signature.as_str()) {
                    return;
                }
                let estate_uuid_str = Uuid::from_bytes(self.handle.estate_uuid).to_string().to_uppercase();
                if let Err(e) = graph_centrality_duty(&self.coord, &self.handle, &estate_uuid_str, now_epoch_secs) {
                    eprintln!(
                        "AutonomicGovernor: graph-centrality producer error for estate {:?}: {e}",
                        Uuid::from_bytes(self.handle.estate_uuid)
                    );
                } else {
                    self.last_centrality_signature = Some(signature);
                }
            },
        );

        // ── Preference producer ────────────────────────────────────────────
        //
        // The PRODUCER for the recall `preference` score column — the sibling of
        // the graph-centrality producer. Cadence gating: fire when
        // elapsed >= cadence_ms or never fired (last_preference_secs == None →
        // immediate first fire). On fire, the duty reads the estate's recall-trace
        // reward history through the SAME coordinator the HTTP transport uses,
        // fits per-drawer Bradley-Terry preference strengths via the
        // `learned_preference` oracle, and registers the resulting
        // `PreferenceStore` on the coordinator; the `preference` scoring column
        // reads it.
        //
        // Outcome source (the implicit relevance signal, C-15): each recall trace
        // records a surfaced drawer (`target`) and whether the caller picked it
        // (`used`). Surfaced-and-used is one endorsement (a win vs the neutral
        // baseline in the fitter's anchor reduction); surfaced-and-passed-over is
        // one dismissal. "What users picked vs passed over", aggregated per drawer.
        //
        // Determinism: no `SystemTime::now()` here — `now_epoch_secs` is the injected
        // tick clock. The duty owns no fitting math (Bradley-Terry is the
        // conformance-gated SubstrateML primitive surfaced by
        // `neuron_kit::learned_preference`); it only shapes the outcomes and
        // caches the strengths. Errors are logged and the loop continues — the
        // producer must never crash the daemon. An estate with no traces registers
        // an empty store (every score 0.0 — correct, identical to "no store
        // registered").
        let preference_elapsed_ms = self
            .last_preference_secs
            .map(|last| ((now_epoch_secs - last) * 1000.0) as u64);
        let preference_fired = match preference_elapsed_ms {
            None => true,                                  // never fired
            Some(ms) => ms >= self.preference_cadence_ms,  // cadence elapsed
        };
        if preference_fired {
            self.last_preference_secs = Some(now_epoch_secs);
            // Watermark gate: skip full Bradley-Terry refit when the live drawer
            // count is unchanged. The count is read through GLK; a failed read
            // (a quiesced estate among them) is logged as a producer error and
            // runs no duty. (Swift's scan logs a throw from its signature read the same way.)
            match live_drawer_count(&self.coord, &self.handle) {
                Err(e) => eprintln!(
                    "AutonomicGovernor: preference producer error for estate {:?}: {e}",
                    Uuid::from_bytes(self.handle.estate_uuid)
                ),
                Ok(pref_count) if self.last_preference_drawer_count == Some(pref_count) => {
                    // Unchanged — scores from last fit still registered.
                }
                Ok(pref_count) => {
                    if let Err(e) = preference_duty(&self.coord, &self.handle, &now_str, now_epoch_secs) {
                        eprintln!(
                            "AutonomicGovernor: preference producer error for estate {:?}: {e}",
                            Uuid::from_bytes(self.handle.estate_uuid)
                        );
                    } else {
                        self.last_preference_drawer_count = Some(pref_count);
                    }
                }
            }
        }

        // ── Pool reducer (novel-token merge-back) + LIVE TAGGER SWAP ───────
        //
        // The in-session learning loop. NEAR-REALTIME: considered every tick
        // (pool_reduce_cadence_ms default 0), fold accumulated novel-token
        // submissions from the pool directory into the writable WordClassTable
        // artifact, then atomically swap the running tagger onto the merged
        // table. Each reduce seeds a missing artifact, reconciles its version
        // (quarantining and reseeding a mismatch from the bundled table; S-25),
        // then loads it before enumerating the pool. An empty/absent pool returns
        // `is_noop()` even after a reseed: only submission files count as consumed
        // or quarantined. The governor skips that swap. A submitted pool file is
        // merged on the next tick; the latency floor is `MOOTX01_BRAIN_TICK_MS`.
        //
        // LIVE SWAP at the safe point: after a NON-NOOP reduce,
        // `swap_global_table_from_precedence` re-resolves the writable artifact
        // (writable-first) and atomically publishes a new `Arc` into the live
        // process-global holder. The running tagger / FDC encode path adopts the
        // table on its very next read — in-session, no process restart
        // (cookbook §1.3/§2.2). The swap is the LAST step after the reduce
        // returns; no reader holds a long-lived snapshot, so it is a safe point.
        // A noop skips the swap even if the reducer seeded or reconciled the artifact.
        //
        // Idempotent + no-op-safe. Errors are logged and the loop continues — a
        // reducer failure must never crash the daemon. The `now` date string is
        // the ISO8601 calendar date (the reducer's `snapshot_date` field).
        let pool_elapsed_ms = self.last_pool_reduce_secs.map(|last| {
            ((now_epoch_secs - last) * 1000.0) as u64
        });
        let pool_cadence_elapsed = match pool_elapsed_ms {
            None => true,                                        // never fired
            Some(ms) => ms >= self.pool_reduce_cadence_ms,       // cadence elapsed
        };
        // pool_reduce_fired is set only when the reduce actually proceeds.
        let mut pool_reduce_fired = false;
        let mut table_swapped = false;
        if pool_cadence_elapsed {
            // Bounded near-realtime drain: reduce at most POOL_REDUCE_FILE_CAP of
            // the OLDEST submissions this tick. A backlog larger than the cap
            // drains over successive ticks. The reduce runs synchronously on the
            // tick, so an unbounded pass would stall it. Skipping the reduce when over
            // cap would never shrink the pool, so the batch cap keeps each tick bounded
            // and always makes progress.
            self.last_pool_reduce_secs = Some(now_epoch_secs);
            pool_reduce_fired = true;
            // The reducer's `now` is the calendar date (YYYY-MM-DD) for the
            // artifact's snapshot_date. Slice the date prefix off the full
            // ISO8601 instant (`YYYY-MM-DDTHH:MM:SSZ`).
            let now_date = &now_str[..now_str.len().min(10)];
            match lattice_lib::pool_reduce(
                &self.pool_dir,
                &self.pool_table_artifact,
                now_date,
                POOL_REDUCE_FILE_CAP,
            ) {
                Ok(result) => {
                    if !result.is_noop() {
                        eprintln!(
                            "AutonomicGovernor: pool reduce merged {} nouns + {} verbs (consumed {}, quarantined {})",
                            result.nouns_added, result.verbs_added, result.consumed, result.quarantined
                        );
                        // Live atomic swap at the safe point: adopt the artifact
                        // in-session only when !result.is_noop(). A noop can have
                        // reseeded the artifact but still skips this swap.
                        // Re-resolves writable-first from the same artifact path.
                        if let Some(v) = lattice_lib::swap_global_table_from_precedence(
                            &self.pool_table_artifact,
                        ) {
                            table_swapped = true;
                            eprintln!("AutonomicGovernor: live word-class table swap → version {v}");
                        }
                    }
                }
                Err(e) => {
                    // A missing or unwritable table artifact is logged and the
                    // tick continues.
                    eprintln!("AutonomicGovernor: pool reduce skipped: {e:?}");
                }
            }
        }

        // GC sweep: reclaim orphaned in-flight ("cur") queue rows for
        // streams whose drainer has died without the daemon restarting. Probes the
        // dreaming drain lease through the coordinator and the signals drain lease
        // through an existing scheduler; stale leases allow cur rows to be reclaimed.
        // Cadence: 30 s (2× DrainLease TTL = 15 s). First tick fires immediately
        // (last_gc_sweep_secs None) to catch jobs left by a previous crashed session.
        //
        // The "encode" stream is NOT swept here — the encode drainer is a background
        // thread in the same process (CorpusKit's run_ingest_drain_loop). When it dies,
        // the process restarts entirely, triggering the on-mount reclaim there.
        // The "dreaming" stream is swept here: `mootx01 dream` is a separate process.
        //
        // Both sweep entry points are GLK-owned. Never mint a lane just to sweep.
        let gc_elapsed_ms = self.last_gc_sweep_secs.map(|last| {
            ((now_epoch_secs - last) * 1000.0) as u64
        });
        let gc_sweep_fired = match gc_elapsed_ms {
            None => true,
            Some(ms) => ms >= self.gc_sweep_cadence_ms,
        };
        if gc_sweep_fired {
            self.last_gc_sweep_secs = Some(now_epoch_secs);
            if let Ok(coord) = self.coord.lock() {
                coord.sweep_stale_in_flight_jobs(&self.handle, now_epoch_secs);
            }
            if let Some(scheduler) = self.scheduler.as_ref() {
                scheduler.sweep_stale_in_flight(now_epoch_secs);
            }
        }

        GovernorReport {
            dreaming_fired,
            signals_ticked,
            graph_analytics_fired,
            graph_centrality_fired,
            preference_fired,
            topology_snapshot_fired,
            pool_reduce_fired,
            table_swapped,
            table_version: lattice_lib::table_version(),
            gc_sweep_fired,
            hnsw_reclaim_fired,
        }
    }
}
