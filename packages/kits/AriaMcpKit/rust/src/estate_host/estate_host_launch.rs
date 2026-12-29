//! `EstateHost::launch`: the per-estate wiring, workers and governor that
//! `start` sets going once.
//!
//! The method is about 330 lines, over the 150-line file limit. It stays whole
//! in this file because splitting it cannot be done without a logic edit.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::SystemTime;

use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::brain::scheduler::api::SignalID as SchedulerSignalID;
use genius_locus_kit::brain::signals::FactExtractionSignal;
use genius_locus_kit::coordinator::ServeTransport;
use genius_locus_kit::EstateHandle;
use neuron_kit::autonomic_governor::AutonomicGovernor;
use neuron_kit::governor_topology_sink::GovernorTopologySink;

use super::anomaly_sweep_body::anomaly_sweep_body;
use super::duty_drain_body::duty_drain_body;
use super::duty_schedule::DutySchedule;
use super::enqueue_signal_duty::enqueue_signal_duty;
use super::fact_cycle_slot::FactCycleSlot;
use super::fact_extraction_startup_report::FactExtractionStartupReport;
use super::fact_worker_body::fact_worker_body;
use super::graph_analytics_handler::graph_analytics_handler;
use super::preference_reconciler::PreferenceReconciler;
use crate::server::redact_estate_secret;
use super::scout_filed_after::scout_filed_after;
use super::startup_fact_extraction_signal::startup_fact_extraction_signal;
use super::startup_fact_extraction_spec::startup_fact_extraction_spec;
use super::{fact_extraction_resolve_latch, EstateHost};
use crate::dispatch::wall_now;
use crate::dream_runner::configure_hnsw_from_registry;
use crate::governor_topology_adapter::StatsStoreTopologySink;
use crate::runtime::{
    activate_lattice_scorer_from_settings, activate_recall_compression_from_settings,
    build_consolidation_cycle, build_contradiction_sweep_cycle, build_fact_extraction_cycle,
    read_estate_preference,
};

/// NeuronKit's default topology cadence, 300 s. NeuronKit keeps the constant
/// private, so the override path restates it. See [`GovernorPoolPaths`](super::GovernorPoolPaths).
const OVERRIDE_TOPOLOGY_CADENCE_MS: u64 = 300_000;

/// NeuronKit's default pool-reduce cadence, 0, which runs the reducer on every
/// tick. NeuronKit keeps the constant private, so the override path restates
/// it. See [`GovernorPoolPaths`](super::GovernorPoolPaths).
const OVERRIDE_POOL_REDUCE_CADENCE_MS: u64 = 0;

impl EstateHost {
    /// Installs the per-estate wiring, registers the standing signals and
    /// starts the workers and the governor. Called once by `start`.
    pub(super) fn launch(&mut self) -> Result<(), String> {
        let coord = Arc::clone(&self.estate.coord);
        let handle: EstateHandle = self.estate.handle;

        // Per-estate resident wiring. This process is the resident for this
        // estate: an import tail queues the basis retrain for the duty worker
        // below instead of leaving it to a caller (a stdio serve does only
        // what it is asked). The progress observers print one stderr line per
        // report, in the drain finisher's format, so a retrain that runs for
        // hours is never silent; the kit records the report for
        // `moot_rebuild_status` and the host prints it.
        if let Ok(coordinator) = coord.lock() {
            coordinator.set_serve_transport(&handle, ServeTransport::Resident);
            coordinator.set_rebuild_progress_observer(
                &handle,
                Some(Arc::new(|p: &genius_locus_kit::coordinator::RebuildProgress| {
                    eprintln!("AriaResident reindex: {} {} — {}/{}", p.phase.as_str(), p.model_id, p.done, p.total);
                })),
            );
            coordinator.set_centroid_rebuild_progress_observer(
                &handle,
                Some(Arc::new(|p: &genius_locus_kit::coordinator::CentroidRebuildProgress| {
                    eprintln!("AriaResident container centroids — {}/{} sources", p.done, p.total);
                })),
            );
        }

        // The governor is built here and started last, with `spawn_with_before_tick`,
        // so the host holds its `GovernorThread` and can stop and join it.
        // The topology sink comes from the shared stats store whichever pool the
        // governor uses. NeuronKit holds it as a `Box<dyn GovernorTopologySink>`
        // and so stays free of observer_sink. Without a pool override the
        // governor takes the platform pool and the environment cadences. With
        // one (a test) it takes the override's paths and NeuronKit's default
        // cadences, and it keeps the same sink, so a configured sink is never
        // dropped.
        let topology_sink: Option<Box<dyn GovernorTopologySink>> =
            self.config.stats_store.clone().map(|store| {
                Box::new(StatsStoreTopologySink::new(store)) as Box<dyn GovernorTopologySink>
            });
        let mut governor = match self.config.pool_paths.as_ref() {
            None => AutonomicGovernor::new_with_topology_sink(
                Arc::clone(&coord),
                handle,
                topology_sink,
            ),
            Some(paths) => AutonomicGovernor::new_for_testing_with_pool(
                Arc::clone(&coord),
                handle,
                OVERRIDE_TOPOLOGY_CADENCE_MS,
                topology_sink,
                OVERRIDE_POOL_REDUCE_CADENCE_MS,
                paths.dir.clone(),
                paths.table_artifact.clone(),
            ),
        };
        // From here the governor's stop signal is the host's stop signal.
        self.halt = governor.stop_signal();

        // The HNSW maintenance handle through its single named wiring point.
        // `configure_hnsw_from_registry` reads the registered VectorStore for
        // this estate and installs a `VectorStoreHNSWAdapter`; a LocusOnly
        // estate (no VectorStore) returns false, and the base EWC prune still
        // runs. Coverage, stated precisely so nobody over-reads it: the
        // integration tests drive the wiring function directly, so they prove
        // that it works, and the host tests start hosts, so they prove the
        // host runs. No test observes that THIS line ran; deleting it leaves
        // the suite green. A host can be built and started without a
        // transport, which is the seam a test of this line needs. Keeping the
        // wiring as one named call keeps the remaining risk to one reviewable
        // line.
        configure_hnsw_from_registry(&mut governor, &coord, &handle);

        // Install the per-wing structural telemetry scan before the first tick.
        governor.set_graph_analytics_handler(graph_analytics_handler());

        let settings_dir = self.settings_dir().map(std::path::Path::to_path_buf);
        let dir = settings_dir.as_deref();

        let hunt_coord = Arc::clone(&coord);
        let hunt_previous_fire: Arc<Mutex<Option<i64>>> = Arc::new(Mutex::new(None));
        let hunt_lookback_ms = i64::try_from(
            genius_locus_kit::brain::signals::ContradictionScoutSignal::HUNT_LOOKBACK_SECONDS
                .saturating_mul(1_000),
        )
        .unwrap_or(i64::MAX);
        let hunt_cycle: Arc<dyn Fn() -> Result<(usize, usize), String> + Send + Sync> =
            Arc::new(move || {
                // This cycle and the fold, training and tournament cycles below
                // read the wall clock on purpose: each fire is a real-time event
                // of a long-lived daemon, not a replayable computation, so there
                // is no `now` to inject.
                let now_ms = wall_now();
                let previous = hunt_previous_fire
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .replace(now_ms);
                let filed_after = scout_filed_after(now_ms, previous, hunt_lookback_ms);
                match hunt_coord.lock() {
                    Ok(coordinator) => coordinator
                        .hunt_contradictions(
                            &handle,
                            "minilm-v6",
                            50, // probe_limit: DEFAULT_PROBE_LIMIT from VectorSimilaritySignal
                            Some(filed_after),
                            64, // proximity_threshold: architecture-spec Hamming cap
                            now_ms,
                        )
                        .map(|report| (report.proposed.len(), report.borderline.len()))
                        .map_err(|e| format!("{e:?}")),
                    Err(e) => Err(format!("coordinator lock poisoned: {e}")),
                }
            });
        // Live anomaly closure (signal 12, AnomalySweepSignal): enqueue only
        // (§ DUTY_LIFECYCLE). The anomaly worker scores owed rooms off the
        // tick, and only the rooms touched since their last scoring.
        let anomaly_coord = Arc::clone(&coord);
        let anomaly_cycle: Arc<dyn Fn() -> Result<i64, String> + Send + Sync> =
            Arc::new(move || enqueue_signal_duty(&anomaly_coord, &handle, DutyKind::AnomalySweep));
        // Live span-encode closure: the duty encodes drawers whose bit 27 is
        // clear, then sweeps retired facts' span vectors and encodes facts
        // whose bit 14 is clear, under the registered encoder; nothing is
        // encoded when no encoder is active. Enqueue only: the span worker
        // pays the batch off the tick.
        let span_coord = Arc::clone(&coord);
        let span_encode_cycle: Arc<dyn Fn() -> Result<i64, String> + Send + Sync> =
            Arc::new(move || enqueue_signal_duty(&span_coord, &handle, DutyKind::SpanEncode));

        // Duty limits, then the process ONNX Runtime path from `ort_library`,
        // then the opt-in learned scorers, then the fact cycle, which
        // activates the estate's selected provider inside each run while the
        // master setting is On. Signal 14 (FactExtractionSignal) only enqueues
        // the fact duty; the fact worker pays each batch through this cycle.
        // `None` is a fail-quiet unavailable-provider result, not a server
        // error; the preference reconciler builds the cycle again when the
        // switch turns on and when signal 14 is registered again. The runtime
        // step runs after the estate opened. The serve already recorded the
        // default estate's path before any open. The recorded path is process-wide:
        // when this estate's settings name another library, repeating the step
        // here changes it for the whole process, every served estate included,
        // and only while no runtime is loaded.
        if let Ok(mut coordinator) = coord.lock() {
            coordinator.configure_duty_limits(&handle, self.config.duty_limits);
        }
        self.record_ort_library(dir);
        // The scorer activation returns true when its per-handle slot is set;
        // that slot is cleared again when a `Host` stop ends the estate.
        self.recall_scorer_activated = activate_recall_compression_from_settings(&handle, dir);
        let secret = self.config.connection_secret.clone();
        if let Err(error) = activate_lattice_scorer_from_settings(&coord, &handle, dir) {
            eprintln!(
                "AriaResident lattice scorer not activated: {}",
                redact_estate_secret(&error.to_string(), secret.as_deref())
            );
        }
        let fact_extraction_cycle = build_fact_extraction_cycle(&coord, handle, dir, secret.as_deref());
        let fact_cycle_slot: FactCycleSlot = Arc::new(Mutex::new(fact_extraction_cycle.clone()));

        let schedule = DutySchedule::new(
            self.config.duty_cadence_secs,
            self.config.fast_cadence_secs,
            self.config.slow_duty_secs,
            self.config.anomaly_sweep_secs,
        );
        self.spawn_worker(
            "estate-host-anomaly-sweep".to_owned(),
            schedule.period(DutyKind::AnomalySweep),
            anomaly_sweep_body(Arc::clone(&coord), handle, secret.clone()),
        )?;
        let gate = coord.lock().unwrap_or_else(PoisonError::into_inner).foreground_gate();
        for (kind, enqueues) in [
            (DutyKind::SpanEncode, true),
            (DutyKind::SubjectBackfill, true),
            (DutyKind::LatticeScore, true),
            (DutyKind::WingLexicon, true),
            (DutyKind::RoomTopics, true),
            (DutyKind::ChestRebin, true),
            (DutyKind::FactsBackfill, false),
            (DutyKind::RetrainBasis, false),
            (DutyKind::RootRebuild, true),
        ] {
            self.spawn_worker(
                format!("estate-host-duty-{}", kind.wire_name()),
                schedule.period(kind),
                duty_drain_body(Arc::clone(&coord), gate.clone(), handle, kind, enqueues, secret.clone()),
            )?;
        }
        self.spawn_worker(
            "estate-host-fact-extraction".to_owned(),
            schedule.period(DutyKind::FactExtraction),
            fact_worker_body(Arc::clone(&coord), handle, Arc::clone(&fact_cycle_slot), secret.clone()),
        )?;
        for body in std::mem::take(&mut self.pending_test_workers) {
            self.spawn_worker("estate-host-test".to_owned(), self.duty_cadence(), body)?;
        }

        // Signal 11 (ConsolidationSignal) and the contradiction sweep are
        // preference-gated: each cycle is built only when the estate's switch
        // is not Off, and `None` registers no signal at all.
        let consolidation_cycle = build_consolidation_cycle(&coord, handle);
        let contradiction_sweep_cycle = build_contradiction_sweep_cycle(&coord, handle);
        // Maintenance family (maintenance-daemon, decay-sweep,
        // by-reference-validity): each drives one category of the governor's
        // own maintenance engine and registers only while the estate's
        // `maintenance` preference is not Off. An unreadable preference
        // registers nothing, the same posture as the two sweeps above. The
        // governor tick does not pump the engine; these signals are its only
        // drive.
        let preference_on = |key| {
            read_estate_preference(&coord, &handle, key)
                .map(|setting| setting != genius_locus_kit::EstatePreferenceValue::Off)
                .unwrap_or(false)
        };
        let maintenance_on = preference_on(genius_locus_kit::EstatePreferenceKey::Maintenance);
        let maintenance_cycle = governor.maintenance_tombstone_cycle();
        let decay_cycle = governor.maintenance_decay_cycle();
        let by_reference_cycle = governor.maintenance_by_reference_cycle();
        // Adaptive-recall trio (temporal-causality-fold, training-daemon,
        // end-of-day-tournament): the hourly T-population fold, the hourly
        // training-daemon tick over the coordinator's matrix tier, and the
        // daily tournament that folds the day's recall traces into
        // `recall_ratings`. Registered only while the estate's
        // `adaptive_recall` preference is not Off. Each fire locks the
        // coordinator and reads the wall clock once, like the other resident
        // cycles.
        let adaptive_recall_on = preference_on(genius_locus_kit::EstatePreferenceKey::AdaptiveRecall);
        let fold_coord = Arc::clone(&coord);
        let fold_cycle: Arc<dyn Fn() -> Result<(), String> + Send + Sync> = Arc::new(move || {
            match fold_coord.lock() {
                Ok(mut coordinator) => coordinator
                    .run_temporal_causality_fold(&handle, wall_now())
                    .map_err(|e| format!("{e:?}")),
                Err(e) => Err(format!("coordinator lock poisoned: {e}")),
            }
        });
        let training_coord = Arc::clone(&coord);
        let training_cycle: Arc<dyn Fn() -> Result<String, String> + Send + Sync> = Arc::new(move || {
            match training_coord.lock() {
                Ok(mut coordinator) => coordinator
                    .run_training_tick(&handle, wall_now())
                    .map_err(|e| format!("{e:?}")),
                Err(e) => Err(format!("coordinator lock poisoned: {e}")),
            }
        });
        let tournament_coord = Arc::clone(&coord);
        let tournament_cycle: Arc<
            dyn Fn() -> Result<genius_locus_kit::brain::end_of_day_tournament::TournamentReport, String>
                + Send
                + Sync,
        > = Arc::new(move || match tournament_coord.lock() {
            Ok(coordinator) => coordinator
                .end_of_day_tournament(&handle, wall_now())
                .map_err(|e| format!("{e:?}")),
            Err(e) => Err(format!("coordinator lock poisoned: {e}")),
        });
        let consolidation_on = preference_on(genius_locus_kit::EstatePreferenceKey::Consolidation);
        let contradiction_on = preference_on(genius_locus_kit::EstatePreferenceKey::ContradictionSweep);
        let fact_read = coord.lock().map_err(|e| e.to_string()).and_then(|c| {
            c.provisioned_preference(&handle, genius_locus_kit::EstatePreferenceKey::FactExtraction)
                .map_err(|e| format!("{e:?}"))
        });
        let fact_report = FactExtractionStartupReport::from_master_read(
            fact_read.map_err(|reason| redact_estate_secret(&reason, secret.as_deref())),
        );
        if let Some(line) = &fact_report.line {
            eprintln!("{line}");
        }
        let fact_on = fact_report.master_on;
        let fact_cadence_secs = self.config.duty_cadence_secs.max(1);

        let registered = governor.register_default_standing_signals(
            "minilm-v6",
            SystemTime::now(),
            Some(hunt_cycle),
            Some(anomaly_cycle),
            Some(span_encode_cycle),
            None,
            if consolidation_on { consolidation_cycle.clone() } else { None },
            if contradiction_on { contradiction_sweep_cycle.clone() } else { None },
            maintenance_on.then(|| Arc::clone(&maintenance_cycle)),
            maintenance_on.then(|| Arc::clone(&decay_cycle)),
            maintenance_on.then(|| Arc::clone(&by_reference_cycle)),
            adaptive_recall_on.then(|| Arc::clone(&fold_cycle)),
            adaptive_recall_on.then(|| Arc::clone(&training_cycle)),
            adaptive_recall_on.then(|| Arc::clone(&tournament_cycle)),
        );
        let registered_ids: HashMap<String, SchedulerSignalID> = match registered {
            Ok(registered) => {
                let mut ids: HashMap<String, SchedulerSignalID> = registered.into_iter().collect();
                if let Some(spec) = startup_fact_extraction_spec(
                    startup_fact_extraction_signal(&coord, handle, fact_on, fact_extraction_cycle.as_ref()),
                    fact_cadence_secs,
                ) {
                    let id = governor.register_standing_signal(spec, SystemTime::now());
                    ids.insert(FactExtractionSignal::SIGNAL_NAME.to_string(), id);
                }
                eprintln!(
                    "AriaResident standing signals registered ({} defaults; {})",
                    ids.len(),
                    fact_report.standing_field(fact_extraction_cycle.is_some())
                );
                ids
            }
            Err(e) => {
                eprintln!(
                    "AriaResident standing signals NOT registered (governor signal_tick will benign-skip): {}",
                    redact_estate_secret(&e.to_string(), secret.as_deref())
                );
                HashMap::new()
            }
        };

        let fact_latch = fact_extraction_resolve_latch::FactExtractionResolveLatch::new(
            fact_on,
            fact_extraction_cycle.is_some(),
            registered_ids.contains_key(FactExtractionSignal::SIGNAL_NAME),
        );
        let mut reconcile = PreferenceReconciler {
            coord: Arc::clone(&coord),
            handle,
            connection_secret: secret,
            registered_ids,
            fact_cadence_secs,
            fact_cycle_slot,
            config_dir: settings_dir,
            fact_latch,
            consolidation_cycle,
            contradiction_sweep_cycle,
            maintenance_cycle,
            decay_cycle,
            by_reference_cycle,
            fold_cycle,
            training_cycle,
            tournament_cycle,
        };
        let governor_thread = governor
            .spawn_with_before_tick(move |governor, now| reconcile.before_tick(governor, now))
            .map_err(|error| format!("cannot spawn the governor thread: {error}"))?;
        self.governor = Some(governor_thread);

        if self.config.launches_matrix_refresh {
            self.launch_matrix_refresh()?;
        }
        Ok(())
    }
}
