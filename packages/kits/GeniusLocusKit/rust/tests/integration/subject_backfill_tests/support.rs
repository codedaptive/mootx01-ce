// Shared setup for the subject-backfill tests: the fixture clock, the estate
// opener and the debt seeder.

use std::sync::Arc;

use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;
use locus_kit::estate_types::OwnerCredentials;

pub(super) const NOW: i64 = 1_700_000_000;

pub(super) fn open_estate() -> (EstateCoordinator, genius_locus_kit::EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord
        .open(store, OwnerCredentials::new("subject-backfill-tests"), 0, 100)
        .expect("open must succeed");
    (coord, handle)
}

pub(super) fn seed_debt(coord: &EstateCoordinator, handle: &genius_locus_kit::EstateHandle, count: usize) {
    for i in 1..=count {
        let frame = CaptureFrame::new(
            format!("Debt row number {i} awaiting a subject."),
            CaptureChannel::Typed,
            "backfill-tests",
            LatticeAnchor::udc("000"),
            "subject-backfill-tests",
            "test-model-v1",
        );
        coord.capture(handle, frame, NOW).expect("capture must succeed");
    }
}
