//! Fixtures shared by the bitmap evaluator test suites.

use super::super::*;
pub(super) use crate::adjectives::{AdjectiveSensitivity, State, Trust};
pub(super) use crate::drawer_operational::DrawerFeatureFlags;
pub(super) use crate::drawer_store_inmemory::InMemoryDrawerStore;
pub(super) use crate::provenance::{Channel, Confidence, Confirmation, SourceType};
pub(super) use std::sync::Arc;
pub(super) use uuid::Uuid;

pub(super) const NOW: i64 = 1_700_000_000;

pub(super) fn make_store() -> Arc<InMemoryDrawerStore> {
    // InMemoryDrawerStore::new allocates InMemoryStorage internally —
    // backend identity is visible at the type, not the argument.
    Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap())
}

pub(super) fn base_drawer(id: &str) -> Drawer {
    let mut d = Drawer::new(id, "content", "test-parent", "alice", NOW, "test-v1");
    // Default the state/trust/sensitivity axes so the evaluator's
    // implicit-default filters do not eliminate the sample row:
    //
    // - state = Active (raw 0, in know-now cluster A; cluster = (raw >> 4) & 0x3 == 0) ✓
    // - sensitivity ≤ Normal (raw 0) ✓
    // - trust = Verbatim (raw 0, < 4) ✓
    // - confirmation = UserConfirmed on every sample row, so the tests that filter on
    //   confirmation see it set. No confirmation default is inserted, so this value is
    //   not needed to pass the default chain.
    d.provenance = Confirmation::UserConfirmed.raw_value() << 18;
    d
}

pub(super) fn make_frame(filters: Vec<Filter>) -> RecallFrame {
    RecallFrame::new(filters)
}
