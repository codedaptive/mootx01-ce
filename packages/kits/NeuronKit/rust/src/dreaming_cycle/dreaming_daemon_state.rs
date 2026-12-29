// dreaming_cycle/dreaming_daemon_state.rs
//
// The `DreamingDaemonState` struct.

use std::collections::BTreeMap;
use serde::{Deserialize, Serialize};

/// The dreaming daemon's across-cycle state, captured for persistence so a
/// restart continues instead of re-discovering and re-proposing.
/// `proposed_keys` is a SORTED Vec so the serialized manifest value is byte-stable.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DreamingDaemonState {
    pub last_timer_fire_epoch_secs: Option<f64>,
    pub proposed_keys: Vec<String>,
    pub last_reindex_vocab: i64,
    pub consolidated: BTreeMap<String, f32>,
    pub cycle_count: i64,
    /// Per-pair co-recall counts: how many distinct recall events have co-recalled
    /// the drawer pair (a, b). Keyed by the canonical pair key (`candidate_key(a,
    /// b)` — lexicographic "min|max"), which is the same format used for
    /// `consolidated` and `proposed_keys`. Consumed by the dreaming drain (not
    /// this module) to gate `min_attempts` against real co-recall evidence.
    /// `#[serde(default)]` means deserializing an older persisted state that
    /// lacks the field starts with an empty map rather than failing, preserving
    /// backward compatibility across daemon restarts.
    #[serde(default)]
    pub co_recall_counts: BTreeMap<String, u64>,
    /// Epoch-seconds timestamp of the last REM-THETA (daily consolidation) cycle
    /// run. None = never run. Used by the THETA due-check to gate on the 24 h
    /// cadence. Persisted via /manifest-backed daemon state so stdio estates consolidate on
    /// their next invocation even after a restart. `#[serde(default)]`
    /// keeps older persisted states loading cleanly when this field is absent.
    #[serde(default)]
    pub last_theta_run_epoch_secs: Option<f64>,
    /// Epoch-seconds timestamp of the last REM-BETA (weekly prune) cycle run.
    /// None = never run. Persisted alongside THETA and OMEGA.
    #[serde(default)]
    pub last_beta_run_epoch_secs: Option<f64>,
    /// Epoch-seconds timestamp of the last REM-OMEGA (biweekly retire) cycle run.
    /// None = never run. Persisted alongside THETA and BETA.
    #[serde(default)]
    pub last_omega_run_epoch_secs: Option<f64>,
    /// Per-pair epoch seconds of the last co-recall, keyed like
    /// `co_recall_counts`; the latest co-recall wins. REM-BETA's age prune
    /// reads it (S-623). A pair in `consolidated` or `co_recall_counts` with
    /// no time here gets one when the next ALPHA, THETA or BETA cycle starts.
    /// `#[serde(default)]`: a state saved without the field loads empty.
    #[serde(default)]
    pub last_co_recalled_epoch_secs: BTreeMap<String, f64>,
}
