use std::sync::Arc;

use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;

const NOW: i64 = 1_790_000_200_000;

#[test]
fn no_foreground_count_on_a_dirty_census() {
    let mut coord = EstateCoordinator::new();
    let estate: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord.open(estate, OwnerCredentials::new("no-foreground-count"), 0, 100).unwrap();
    coord.duty_debt_at(&handle, DutyKind::ChestRebin, NOW).unwrap();
    let cursor = coord.duty_census(&handle).unwrap().cursor;
    coord.capture(&handle, CaptureFrame::new("a structural write after the count", CaptureChannel::Typed,
        "no-foreground-count", LatticeAnchor::udc("000"), "no-foreground-count", "test-v1"), NOW).unwrap();
    coord.duty_batch_ran(&handle, DutyKind::ChestRebin);

    coord.enqueue_owed_duties(&handle, NOW + 1_000).unwrap();
    let last_folded = coord.audit_events(&handle, cursor, 1_000).unwrap().last().map(|event| event.hlc);

    let census = coord.duty_census(&handle).unwrap();
    let reading = census.readings.get(&DutyKind::ChestRebin).map(|r| r.at_millis);
    let rows: [(&str, bool); 5] = [
        ("the audit log is folded through the capture", last_folded.is_some() && census.cursor == last_folded),
        ("the dirty duty is not recounted", census.dirty.contains(&DutyKind::ChestRebin)),
        ("its reading is the one taken before", reading == Some(NOW)),
        ("no other duty is read", census.readings.len() == 1),
        ("the dirty duty is queued for the drain", !coord.enqueue_duty(&handle, DutyKind::ChestRebin, NOW + 1_000).unwrap()),
    ];
    for (row, holds) in rows {
        assert!(holds, "{row}");
    }
}
