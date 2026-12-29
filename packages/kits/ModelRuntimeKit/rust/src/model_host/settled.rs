use crate::ModelRuntimeBackend;
use super::ModelHostError;

/// What a leader's settle step hands back: the flight's outcome, and the backend a
/// discarded load produced, which the leader unloads once the host lock is released
/// and before it publishes the outcome (so `unload_all_within` waiting on the flight sees
/// it unloaded).
pub(super) struct Settled<T> {
    pub(super) outcome: Result<T, ModelHostError>,
    pub(super) orphan: Option<Box<dyn ModelRuntimeBackend>>,
}
