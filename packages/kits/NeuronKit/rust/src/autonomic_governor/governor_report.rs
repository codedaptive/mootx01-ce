// autonomic_governor/governor_report.rs
//
// The `GovernorReport` struct.

/// What one governor tick fired — returned from `tick()` for tests.
#[derive(Debug, Clone, PartialEq)]
pub struct GovernorReport {
    pub dreaming_fired: bool,
    /// Standing-signal scheduler ticked this tick, even if it has no active signals.
    /// False before any registration, when GLK could not mint the lane, or when
    /// its tick returned an error (logged); mint errors are logged, and mint
    /// retries happen only while registrations are pending.
    pub signals_ticked: bool,
    /// Graph-analytics cadence elapsed this tick (first tick, then every cadence).
    /// True whether or not a handler is installed and whatever the handler returns.
    pub graph_analytics_fired: bool,
    /// Graph-centrality producer duty fired this tick. True when the cadence
    /// elapsed: the duty read the estate structure graph, computed per-drawer
    /// eigenvalue centrality via the keystones oracle, and registered the
    /// `GraphCache` the recall `graph` column reads. The flag reflects the cadence gate;
    /// the registration happens whenever the gate fires (an empty estate
    /// registers an empty cache — every score 0.0, which is correct).
    pub graph_centrality_fired: bool,
    /// Preference producer duty fired this tick. True when the cadence elapsed:
    /// the duty read the estate's recall-trace reward history, fitted per-drawer
    /// Bradley-Terry preference strengths via the `learned_preference` oracle, and
    /// registered the `PreferenceStore` the recall `preference` column reads.
    /// The flag reflects the
    /// cadence gate; the registration happens whenever the gate fires (an estate
    /// with no traces registers an empty store — every score 0.0, which is
    /// correct).
    pub preference_fired: bool,
    /// Topology snapshot duty fired this tick. True when the cadence elapsed
    /// regardless of whether `topology_sink` is Some — the field reflects the
    /// cadence gate only, not sink presence.
    pub topology_snapshot_fired: bool,
    /// Pool reducer ran this tick (novel-token merge-back). True when the
    /// near-realtime cadence gate elapsed (default every tick), even on an
    /// empty-pool no-op or a logged reduce error. A noop may have reseeded the
    /// artifact but triggers no swap; a NON-NOOP result can publish the table
    /// IN-SESSION via the live swap below (cookbook §1.3/§2.2).
    pub pool_reduce_fired: bool,
    /// True when this tick LIVE-SWAPPED the word-class table after a non-noop
    /// reduce — the running tagger adopted the new table in-session (no restart).
    /// False on a noop/absent reduce, even after an artifact reseed.
    pub table_swapped: bool,
    /// The word-class table version after this tick. Bumped on every live swap;
    /// lets tests/telemetry observe in-session learning.
    pub table_version: u64,
    /// True when this tick dispatched a GC sweep: probed stream drain leases and
    /// reclaimed orphaned cur→new rows for stale streams. False when the cadence
    /// has not yet elapsed (30 s default).
    pub gc_sweep_fired: bool,
    /// True when REM-BETA fired this tick AND an HNSW maintenance handle was
    /// installed at tick time. When true,
    /// both `compact_float_index_tombstones` and `reclaim_superseded_generations`
    /// were dispatched to the handle. False when BETA did not fire this tick OR
    /// when `hnsw_maintenance` was `None` (handle not yet injected).
    /// Mirrors Swift `GovernorReport.hnswReclaimFired`.
    ///
    /// Discriminating field for the production-wiring test: allows tests to
    /// assert that the governor as PRODUCTION CONSTRUCTS IT (via `EstateHost::launch`) has
    /// the handle installed before the first BETA tick fires.
    pub hnsw_reclaim_fired: bool,
}
