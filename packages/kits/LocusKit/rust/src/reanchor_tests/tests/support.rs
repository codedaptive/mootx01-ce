use crate::adjectives::{State, Trust};
use crate::drawer::Drawer;
use crate::drawer_operational::CaptureChannel;
use crate::drawer_store::DrawerStore;
use crate::drawer_store_inmemory::InMemoryDrawerStore;
use crate::estate::Estate;
use crate::estate_types::{LatticeAnchor, OwnerCredentials};
use crate::frames::{CaptureFrame, MutationKind};
use std::sync::Arc;

// -----------------------------------------------------------------------
// Fixture helpers
// -----------------------------------------------------------------------

/// The instant (epoch ms, 2027-01-15) the fixtures pass to `mutate_at`: later than every
/// fixed store, capture, seed and reanchor instant these tests use.
const MUTATE_NOW: i64 = 1_800_000_000_000;

pub(super) fn make_store() -> Arc<InMemoryDrawerStore> {
    // InMemoryDrawerStore::new allocates InMemoryStorage internally —
    // backend identity is visible at the type, not the argument.
    Arc::new(InMemoryDrawerStore::new(1_700_000_000, None).unwrap())
}

pub(super) fn make_estate() -> Estate {
    let store = Arc::new(InMemoryDrawerStore::new(1_700_000_000, None).unwrap());
    Estate::create(store, OwnerCredentials::new("owner"), None).unwrap()
}

pub(super) fn basic_capture(
    estate: &Estate,
    content: &str,
    room: &str,
    udc: &str,
) -> crate::drawer::Drawer {
    let frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        room,
        LatticeAnchor::udc(udc),
        "test-agent",
        "test-model-v1",
    );
    estate.capture(frame, 1_700_000_001).unwrap()
}

pub(super) fn audit_event_count(store: &dyn DrawerStore, id: &str) -> usize {
    store.audit_events_for_row(id).unwrap().len()
}

pub(super) const ID_ABSENT: &str = "cccccccc-cccc-4ccc-8ccc-cccccccccccc";

/// The adjective state axis (bits 0-5) of a stored drawer.
pub(super) fn adjective_state_raw(estate: &Estate, id: &str) -> i64 {
    estate.store.get_drawer(id).unwrap().unwrap().adjective_bitmap & 63
}

/// A Pending drawer, inserted with state raw 1 through `add_drawer`. The
/// transition validator refuses Active to Pending, so no verb reaches
/// Pending from a captured drawer; the seed is the only route. Mirrors
/// `pending_drawer` in estate_verbs/tests/support.rs.
pub(super) fn pending_drawer(estate: &Estate) -> String {
    let room = basic_capture(estate, "pending room anchor", "study", "000");
    let mut drawer = Drawer::new(
        uuid::Uuid::new_v4().to_string(),
        "pending drawer",
        room.parent_node_id.clone(),
        "alice",
        1_700_000_001_000,
        "test-v1",
    );
    drawer.adjective_bitmap = State::Pending.raw_value();
    estate.store.add_drawer(&drawer, 1_700_000_001_000).unwrap();
    drawer.id
}

/// A Contested drawer, reached through the Contest verb from Active.
pub(super) fn contested_drawer(estate: &Estate) -> String {
    let d = basic_capture(estate, "contested target", "study", "000");
    estate.mutate_at(&d.id, MutationKind::Contest, None, MUTATE_NOW).unwrap();
    d.id
}

/// An Accepted drawer, reached as the accept tests reach it: trust lifted to
/// Canonical, then Accept.
pub(super) fn accepted_drawer(estate: &Estate) -> String {
    let d = basic_capture(estate, "accepted target", "study", "000");
    estate.mutate_at(&d.id, MutationKind::CorrectTrust(Trust::Canonical), None, MUTATE_NOW).unwrap();
    estate.mutate_at(&d.id, MutationKind::Accept, None, MUTATE_NOW).unwrap();
    d.id
}

/// Reanchors `id` to `room` through the gated store write and checks the
/// contract: the three bitmaps are unchanged, the audit trail gains exactly
/// one `mutate` row, and the new room is visible on re-read.
pub(super) fn assert_reanchor_writes_one_mutate(estate: &Estate, id: &str, room: &str) {
    let before = estate.store.get_drawer(id).unwrap().unwrap();
    let count_before = audit_event_count(estate.store.as_ref(), id);

    estate
        .store
        .reanchor_gated(id, Some(room), None, None, "test", None, 1_700_000_500)
        .unwrap();

    let after = estate.store.get_drawer(id).unwrap().unwrap();
    assert_eq!(after.adjective_bitmap, before.adjective_bitmap, "adjective bitmap moved");
    assert_eq!(after.operational_bitmap, before.operational_bitmap, "operational bitmap moved");
    assert_eq!(after.provenance, before.provenance, "provenance bitmap moved");
    assert_eq!(audit_event_count(estate.store.as_ref(), id), count_before + 1, "audit row count");
    let events = estate.store.audit_events_for_row(id).unwrap();
    assert_eq!(events.last().unwrap().verb.as_str(), "mutate", "audit verb");
    let names = estate.store.resolve_node_names(&[after.parent_node_id.clone()]).unwrap();
    let (_, resolved) = names.get(&after.parent_node_id).expect("room node must resolve");
    assert_eq!(resolved, room, "new placement visible on re-read");
}
