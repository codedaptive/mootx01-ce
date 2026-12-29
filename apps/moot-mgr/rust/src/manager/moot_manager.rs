use std::sync::Arc;

use observer_sink::StatsStore;

use super::FdcFacts;

/// The MOOTx01 observer/manager. Owns the central stats store, the global
/// monitoring switch, and the retention window.
///
/// The Rust store (`observer_sink::StatsStore`) is synchronous, so this type is
/// synchronous too, with no actor. The resident host shares it as
/// `Arc<Mutex<MootManager>>` (docs/reference/MOOT_MGR_INTERFACE.md). The clock
/// boundary is the caller's: every method that needs "now" takes it as an
/// epoch-seconds parameter (determinism rule).
pub struct MootManager {
    pub(super) config: crate::manager_config::ManagerConfig,
    /// Explicit daemon base; `None` resolves the environment and port file per call.
    pub(super) daemon_base: Option<String>,
    /// The owned stats store. `Some` after `start()` succeeds.
    pub(super) store: Option<StatsStore>,
    /// Runtime override of the retention window (set via the gated control
    /// channel `set retention`). `None` means "use config.retention_window_secs".
    ///
    /// Persisted to the prefs sidecar (`ManagerPrefs`, `<store-stem>-prefs.json`) next to
    /// the stats store so the override survives process restart. Loaded in `start()`
    /// and written in `set_retention`. The manager owns that directory, so it owns the
    /// sidecar file.
    pub(super) retention_override_secs: Option<i64>,
    /// The dashboard's default topology view: always a known view id. Restored from the
    /// prefs sidecar in `start()` and written by `set_topology_default_view`.
    pub(super) topology_default_view: &'static str,
    /// The cutoff (epoch seconds) the most-recent retention pass used, surfaced
    /// by /api/config. Held in-process (the store has no public reader for its
    /// retention-cutoff control row). Seeded to epoch zero (matches the store's
    /// own seed) until the first pass runs.
    pub(super) last_retention_cutoff_epoch: f64,
    /// The FDC facts the graph, lexicon and lattice payloads read: `LatticeFdc`.
    pub(super) fdc: Arc<dyn FdcFacts>,
}
