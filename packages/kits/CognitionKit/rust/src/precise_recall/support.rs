//! Test setup for precise_recall: the fixed clock and an in-memory estate seeded with rows.

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use std::sync::Arc;

use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;

pub(super) const NOW: i64 = 1_700_000_000;

pub(super) fn coord_with_rows(contents: &[&str]) -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let h = coord
        .open(store, OwnerCredentials::new("owner"), 0, 100)
        .unwrap();
    for c in contents {
        let frame = CaptureFrame::new(
            *c,
            CaptureChannel::Typed,
            "history",
            LatticeAnchor::udc("94"),
            "alice",
            "test-v1",
        );
        coord.capture(&h, frame, NOW).unwrap();
    }
    (coord, h)
}
