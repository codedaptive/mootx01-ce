// solver_bandit/dreaming_trigger_mode.rs
//
// The `DreamingTriggerMode` enum.

use serde::{Deserialize, Serialize};

// MARK: - Public API

/// How the dreaming daemon decides when to run a cycle.
///
/// Declaration order is timer → event → hybrid. Serialised as lowercase
/// strings, which are the stored JSON names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DreamingTriggerMode {
    /// Tick purely on the configured interval. The v1 default.
    /// `DreamingDaemon::pump` fires on the cadence; `pump_on_event`
    /// returns `None` unconditionally.
    Timer,
    /// Tick in response to estate activity: a co-occurrence observation
    /// count at or above `DreamingPolicy::event_observation_threshold`
    /// triggers a cycle via `pump_on_event`. The timer path (`pump`)
    /// returns `None` in this mode.
    Event,
    /// Combine timer cadence with event triggers. Both `pump` and
    /// `pump_on_event` are active; the resident loop calls both so
    /// neither signal is missed.
    Hybrid,
}
