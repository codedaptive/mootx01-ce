use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use genius_locus_kit::brain::scheduler::api::SignalID as SchedulerSignalID;
use genius_locus_kit::{EstateCoordinator, EstateHandle};

use super::{fact_cycle_slot, fact_extraction_resolve_latch};

/// The host-owned step the governor runs ahead of every tick: queue the
/// duties the estate owes, then reconcile the preference-gated standing
/// signals against the estate's current preferences. The step runs on the
/// governor thread and owns the cycles the signals fire.
pub(super) struct PreferenceReconciler {
    pub(super) coord: Arc<Mutex<EstateCoordinator>>,
    pub(super) handle: EstateHandle,
    pub(super) connection_secret: Option<String>,
    /// Signals currently registered, by name.
    pub(super) registered_ids: HashMap<String, SchedulerSignalID>,
    /// The fact-extraction signal's period in seconds.
    pub(super) fact_cadence_secs: u64,
    /// The fact-extraction cycle the fact duty worker pays through: set by
    /// each build, emptied by a build that finds none.
    pub(super) fact_cycle_slot: fact_cycle_slot::FactCycleSlot,
    /// The settings directory the start build read; every rebuild reads it too.
    pub(super) config_dir: Option<PathBuf>,
    /// Keeps a rebuild that found no extractor from repeating every tick.
    pub(super) fact_latch: fact_extraction_resolve_latch::FactExtractionResolveLatch,
    pub(super) consolidation_cycle: Option<
        Arc<
            dyn Fn() -> Result<genius_locus_kit::brain::consolidation_cycle::ConsolidationSweepReport, String>
                + Send
                + Sync,
        >,
    >,
    pub(super) contradiction_sweep_cycle: Option<
        Arc<
            dyn Fn() -> Result<
                    genius_locus_kit::brain::conflict_projection_sweep::ConflictTunnelProposalReport,
                    String,
                > + Send
                + Sync,
        >,
    >,
    pub(super) maintenance_cycle: Arc<dyn Fn() -> Result<i64, String> + Send + Sync>,
    pub(super) decay_cycle: Arc<dyn Fn() -> Result<i64, String> + Send + Sync>,
    pub(super) by_reference_cycle: Arc<dyn Fn() -> Result<i64, String> + Send + Sync>,
    pub(super) fold_cycle: Arc<dyn Fn() -> Result<(), String> + Send + Sync>,
    pub(super) training_cycle: Arc<dyn Fn() -> Result<String, String> + Send + Sync>,
    pub(super) tournament_cycle: Arc<
        dyn Fn() -> Result<genius_locus_kit::brain::end_of_day_tournament::TournamentReport, String>
            + Send
            + Sync,
    >,
}
