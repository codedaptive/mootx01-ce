//! `AriaMemoryListSnapshotProvider`: the production memory list provider over
//! the coordinator's registered storage.

use std::sync::{Arc, Mutex};

use genius_locus_kit::EstateCoordinator;

use super::CallEventWindow;

/// Concrete v2 provider over the coordinator's registered production storage.
/// The coordinator is mutexed because its runtime registry has interior
/// mutability and must remain behind the transport's serialized access seam.
pub struct AriaMemoryListSnapshotProvider<A> {
    pub(super) coordinator: Arc<Mutex<EstateCoordinator>>,
    pub(super) authority: A,
    /// Renders a drawer's event time (epoch millis) as the ISO8601 string
    /// every list row carries. Supplied by the constructor's caller: the
    /// selected surface passes `result_composer::iso8601_flex`.
    pub(super) event_time_iso: fn(i64) -> String,
    /// The call's start_date / end_date window as
    /// inclusive epoch-millisecond bounds, `Ok(None)` when the call gave
    /// none, `Err((path, message))` when a bound was malformed. Supplied by
    /// the constructor's caller, which reads the call's arguments.
    pub(super) call_event_window: CallEventWindow,
}
