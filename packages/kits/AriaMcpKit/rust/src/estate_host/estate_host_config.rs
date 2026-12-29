use std::path::PathBuf;
use std::sync::Arc;

use genius_locus_kit::brain::duty_queue::DutyLimits;

use super::{EstateHostOwnership, EstatePidMarker, GovernorPoolPaths};

/// Configuration of one host.
///
/// `new` gives the product defaults: no marker, no matrix launch, no stats
/// store, the product cadences and the platform pool. A caller sets the fields
/// it needs. A test also sets `pool_paths`, so the host stays off the pool.
#[derive(Clone)]
pub struct EstateHostConfig {
    /// Who ends the estate's life.
    pub ownership: EstateHostOwnership,
    /// The marker written on start and removed on stop. Honoured only for
    /// `EstateHostOwnership::Host`.
    pub marker: Option<EstatePidMarker>,
    /// The governor's pool locations. `None` is the product configuration: the
    /// platform pool directory and table artifact, and the cadences from the
    /// environment. `Some` is the test override, which a host test always sets
    /// so that no host reads or writes the operator's pool. See
    /// [`GovernorPoolPaths`].
    pub pool_paths: Option<GovernorPoolPaths>,
    /// Seconds between claims of the fact-extraction worker, and the
    /// fact-extraction signal's cadence. Clamped to at least 1 when used.
    pub duty_cadence_secs: u64,
    /// Seconds between claims of the fast duty workers (span encode, facts
    /// backfill, basis retrain). Clamped to at least 1 when used.
    pub fast_cadence_secs: u64,
    /// Seconds between claims of the five slow duty workers (subject backfill,
    /// lattice score, wing lexicon, room topics, chest re-bin). Clamped to at
    /// least 1 when used.
    pub slow_duty_secs: u64,
    /// Seconds between claims of the anomaly-sweep worker. Clamped to at least
    /// 1 when used.
    pub anomaly_sweep_secs: u64,
    pub launches_matrix_refresh: bool,
    pub launch_now_ms: i64,
    pub connection_secret: Option<String>,
    /// The telemetry store the governor's topology snapshots go to. `None`
    /// means the governor skips topology snapshot writes.
    pub stats_store: Option<Arc<observer_sink::StatsStore>>,
    /// The settings directory the fact-extraction, recall-compression and
    /// lattice-scorer wiring read. `None` is the product configuration
    /// directory.
    pub settings_directory: Option<PathBuf>,
    /// The duty batch limits installed on the estate's handle.
    pub duty_limits: DutyLimits,
}
