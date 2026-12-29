// codechi:test zit
//! Gate for LOCUSKIT_SPEC B-11: the scan bound counts admissible rows.
//!
//! One drawer in room `solo` filed before 300 drawers in room `crowd`: the
//! newest-256 window holds no `solo` row, so a room-scoped recall must widen
//! its window until the match is found.

use std::sync::Arc;

use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, RecallFrame};
use locus_kit::frames::CaptureFrame;

const NOW: i64 = 1_700_000_000_000;

fn frame(content: &str, room: &str) -> CaptureFrame {
    CaptureFrame::new(content, CaptureChannel::Typed, room, LatticeAnchor::udc("0"), "test-agent", "test-embed-v1")
}

#[test]
fn a_filtered_recall_widens_past_the_newest_window() {
    let store: Arc<InMemoryDrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).expect("store"));
    let estate = Estate::create(store as Arc<dyn DrawerStore>, OwnerCredentials::new("owner"), None).expect("estate");
    let solo = estate.capture(frame("the one solo drawer", "solo"), NOW).expect("solo");
    for i in 0..300i64 {
        estate.capture(frame("a crowd drawer", "crowd"), NOW + 1 + i).expect("crowd");
    }
    let hits = estate
        .recall(RecallFrame::new(vec![Filter::Unconfirmed, Filter::InRoom("solo".to_string())]), NOW + 10_000)
        .collect_all();
    assert_eq!(hits.len(), 1, "the room's only drawer lies past the newest-256 window and must still be found");
    assert_eq!(hits[0].id, solo.id);
    // An unfiltered frame keeps the bounded newest window.
    let all = estate.recall(RecallFrame::new(vec![Filter::Unconfirmed]), NOW + 10_000).collect_all();
    assert_eq!(all.len(), 256);
}
