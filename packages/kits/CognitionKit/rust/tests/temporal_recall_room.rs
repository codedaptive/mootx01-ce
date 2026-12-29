// codechi:test rit
//! Temporal recall reports each match's room as the room display name taken
//! from the caller's `node_names` map (keyed by parent node id), `""` when the
//! parent node id is absent from the map (SPEC § 4.10).
//!
//! Fixture: two drawers in rooms "ledger" and "archive"; the map names only
//! the "ledger" node. No corpus is registered, so the coarse grab returns the
//! newest drawers whatever the query says.

use std::collections::HashMap;
use std::sync::Arc;

use cognition_kit::temporal_recall::{run, TemporalGrab, TemporalWindowMode, TEMPORAL_DEFAULT_POOL};
use genius_locus_kit::coordinator::EstateCoordinator;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::Filter;
use locus_kit::frames::CaptureFrame;

const NOW: i64 = 1_700_000_000_000;

#[test]
fn temporal_room_is_display_name() {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let h = coord.open(store, OwnerCredentials::new("owner"), 0, 100).unwrap();
    let capture = |content: &str, room: &str, at: i64| {
        let mut f = CaptureFrame::new(
            content, CaptureChannel::Typed, room, LatticeAnchor::udc("94"), "alice", "test-v1");
        f.wing = Some("w".to_string());
        coord.capture(&h, f, at).unwrap()
    };
    let ledger = capture("ledger reconciliation closed the March batch", "ledger", NOW);
    let archive = capture("archive note about the March batch", "archive", NOW + 1);
    let node_names = HashMap::from([(
        ledger.parent_node_id.clone(),
        ("w".to_string(), "ledger".to_string()),
    )]);

    let outcome = run(
        &coord, &h, "March batch", Filter::Unconfirmed, 10, TEMPORAL_DEFAULT_POOL,
        TemporalWindowMode::Loose, TemporalGrab::Pool, None, None, NOW + 1_000, &node_names,
    )
    .unwrap();
    let room = |id: &str| {
        outcome
            .matches
            .iter()
            .find(|m| m.id == id)
            .map(|m| m.room.clone())
            .unwrap_or_else(|| panic!("drawer {id} must be returned; got {:?}", outcome.matches))
    };
    assert_eq!(room(&ledger.id), "ledger");
    assert_eq!(room(&archive.id), "", "a parent node id absent from node_names yields an empty room");
}
