// dreaming_cycle/dreaming_daemon.rs
//
// The `DreamingDaemon` struct.

use std::collections::{BTreeMap, BTreeSet};
use crate::solver_bandit::{DreamingTriggerMode, SolverBandit};

use super::DreamingPolicy;

// ─── DreamingDaemon ──────────────────────────────────────────────────────────

/// The dreaming daemon's across-cycle state and cycle driver (the async/timer
/// machinery is the runtime's concern, not the algorithm's).
pub struct DreamingDaemon {
    pub policy: DreamingPolicy,
    /// Current trigger mode. Updated
    /// after each cycle by the bandit's Thompson-Sampling re-selection.
    pub trigger_mode: DreamingTriggerMode,
    /// Thompson-Sampling Beta bandit that selects the trigger mode per estate from
    /// observed dreaming-cycle reward (trigger modes: NEURONKIT_SPEC § 12.7). Each cycle updates
    /// the selected arm's posterior and re-selects. Persisted/restored by the host (governor) via the
    /// policy store's `load_bandit`/`save_bandit` seam.
    pub(super) bandit: SolverBandit,
    pub(super) consolidated: BTreeMap<String, f32>,
    pub(super) proposed_keys: BTreeSet<String>,
    pub(super) cycle_count: i64,
    /// Per-pair co-recall counts: the persistent store bumped on each
    /// drained recall window. Keyed by `candidate_key(a, b)`. Restored
    /// from and snapshotted into `DreamingDaemonState.co_recall_counts` so
    /// counts survive daemon restarts. REM-ALPHA (`run_cycle`) and REM-THETA
    /// bump it through `bump_co_recall`; REM-BETA prunes it.
    pub(super) co_recall_counts: BTreeMap<String, u64>,
    /// Epoch-seconds timestamp of the last TIMER-path `pump` fire, or `None`
    /// on first call. Tracks only timer fires so event-path fires in
    /// `.hybrid` mode do not reset the timer countdown; the two paths are
    /// independent. The daemon never reads the system clock; the caller
    /// injects `now`.
    pub(super) last_timer_fire_epoch_secs: Option<f64>,
    /// Vocabulary size at the most recent corpus basis retrain (or at daemon
    /// construction). Sentinel value -1 means "not yet initialised": the
    /// first cycle reads the live vocabulary and stores it as the baseline
    /// WITHOUT firing a retrain (the corpus was just trained on first ingest or
    /// opened from a persisted basis).
    pub(super) last_reindex_vocab: i64,
    /// Fractional vocabulary growth that triggers an auto-reindex. Defaults to
    /// `AUTO_REINDEX_VOCAB_GROWTH_FRACTION`.
    pub(super) reindex_vocab_growth_fraction: f64,
    /// Absolute floor on new vocabulary terms before a retrain, regardless of the
    /// fraction. Defaults to `AUTO_REINDEX_VOCAB_GROWTH_FLOOR`.
    pub(super) reindex_vocab_growth_floor: i64,
    /// Epoch-seconds of the last REM-THETA daily consolidation cycle run.
    /// None = never run (THETA is overdue on the first invocation). Persisted via
    /// the manifest-backed daemon state so the 24 h cadence gate survives restarts.
    pub(super) last_theta_run_epoch_secs: Option<f64>,
    /// Epoch-seconds of the last REM-BETA weekly prune cycle run.
    pub(super) last_beta_run_epoch_secs: Option<f64>,
    /// Epoch-seconds of the last REM-OMEGA biweekly retire cycle run.
    pub(super) last_omega_run_epoch_secs: Option<f64>,
    /// Per-pair epoch seconds of the last co-recall (S-623), set by
    /// `bump_co_recall` and read by REM-BETA's age prune. Snapshotted into
    /// and restored from `DreamingDaemonState.last_co_recalled_epoch_secs`.
    pub(super) last_co_recalled_epoch_secs: BTreeMap<String, f64>,
}
