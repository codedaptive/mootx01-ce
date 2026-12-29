//! Setup shared by the capture-now tests: the instants, the estate and frame
//! builders, and the stamp assertions.

use std::sync::Arc;

use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use locus_kit::node::Node;
use locus_kit::node_store::NodeStore;
use uuid::Uuid;

/// 2000-01-01T00:00:00Z. Provisioning precedes capture instants, not `EVENT_TIME`.
pub(super) const PROVISIONED_AT: i64 = 946_684_800_000;
/// 2001-01-01T00:00:00Z, the supplied `now`, far from the wall clock.
pub(super) const NOW: i64 = 978_307_200_000;
/// One minute after `NOW`: a per-record capture date in a batch.
pub(super) const CAPTURE_DATE: i64 = NOW + 60_000;

pub(super) fn open() -> (Estate, Arc<dyn DrawerStore>) {
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(PROVISIONED_AT, None).expect("store"));
    let estate = Estate::create(store.clone(), OwnerCredentials::new("owner"), None).expect("estate");
    (estate, store)
}

pub(super) fn frame(content: &str, room: &str) -> CaptureFrame {
    let mut capture = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        room,
        LatticeAnchor::udc("0"),
        "bilby",
        "test-embed-v1",
    );
    capture.wing = Some("Study".to_owned());
    capture
}

pub(super) fn node(store: &dyn DrawerStore, id: &str) -> Node {
    let nodes = NodeStore::new(store.storage().expect("storage must be available"), None);
    nodes
        .get_node(Uuid::parse_str(id).expect("node id"))
        .expect("node read")
        .expect("node exists")
}

/// The room a drawer sits in and its wing: each created at `now`, by wall-clock
/// stamp and by HLC.
pub(super) fn assert_room_and_wing_at(store: &dyn DrawerStore, room_id: &str, now: i64) {
    let room = node(store, room_id);
    let wing = node(store, &room.parent_id.expect("a room has a wing").to_string());
    for (label, stamped) in [("room", &room), ("wing", &wing)] {
        assert_eq!(stamped.created_at, now, "{label} created_at");
        assert_eq!(stamped.created_hlc.physical_time, now, "{label} created_hlc");
    }
}

/// The drawer's genesis audit event, and every other event on it, carries `now`.
pub(super) fn assert_audit_at(estate: &Estate, drawer_id: &str, now: i64) {
    let stamps: Vec<i64> = estate
        .audit_trail(drawer_id)
        .expect("audit trail")
        .iter()
        .map(|event| event.hlc.physical_time)
        .collect();
    assert!(!stamps.is_empty(), "a capture writes a genesis audit event");
    assert!(stamps.iter().all(|&stamp| stamp == now), "audit stamps {stamps:?} must all be {now}");
}
