//! The constructor of `AriaMemoryListSnapshotProvider`.

use std::sync::{Arc, Mutex};

use genius_locus_kit::EstateCoordinator;

use super::{AriaMemoryListSnapshotProvider, CallEventWindow};

impl<A> AriaMemoryListSnapshotProvider<A> {
    pub fn new(
        coordinator: Arc<Mutex<EstateCoordinator>>,
        authority: A,
        event_time_iso: fn(i64) -> String,
        call_event_window: CallEventWindow,
    ) -> Self {
        Self {
            coordinator,
            authority,
            event_time_iso,
            call_event_window,
        }
    }
}
