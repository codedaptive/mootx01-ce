//! `V2LowerFailure`: why a lower-kit call failed.

use super::V2MemoryMutationError;

/// Why a lower-kit call failed. Typed ever-accepted erase refusals carry
/// their service error. Typed discipline violations retain raw states so a
/// correction's same-state, non-active refusal is recognised by shape, not
/// by LocusKit's display-only reason. Active and unassigned raws do not name
/// a correction-gate refusal. The debug reason is otherwise read only by the
/// shared lifecycle-gate table and is never rendered. An unrecognised failure
/// is `mutation_unavailable`, so internal wording never leaks.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct V2LowerFailure {
    pub(super) reason: Option<String>,
    pub(super) typed: Option<V2MemoryMutationError>,
    pub(super) discipline_states: Option<(i64, i64)>,
}
