//! Test setup for moment_recipe: the fixtures and helpers its tests share.

use genius_locus_kit::EstateCoordinator;
use std::sync::Arc;
use genius_locus_kit::handle::EstateHandle as GLKHandle;
use locus_kit::{
    drawer_operational::CaptureChannel,
    drawer_store::DrawerStore,
    drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::{LatticeAnchor, OwnerCredentials},
    frames::CaptureFrame,
};

/// Open a fresh in-memory estate.
pub(super) fn open_estate() -> (EstateCoordinator, GLKHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(1_700_000_000, None).unwrap());
    let h = coord
        .open(store, OwnerCredentials::new("owner"), 0, 100)
        .unwrap();
    (coord, h)
}

/// Capture one drawer at capture time `now` (epoch milliseconds).
/// The window reads filter on this capture time. Fixture values are
/// self-consistent, not wall-clock realistic.
pub(super) fn capture_at(coord: &mut EstateCoordinator, h: &GLKHandle, content: &str, now: i64) {
    let frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "study",
        LatticeAnchor::udc("0"),
        "alice",
        "test-v1",
    );
    coord.capture(h, frame, now).unwrap();
}
