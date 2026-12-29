// Shared setup for coordinator_write_path_test: the fixed clock, the
// unregistered handle, the in-memory estate opener and the anchor drawer.

use std::sync::Arc;

use genius_locus_kit::{EstateCoordinator, EstateHandle};

/// A handle whose UUID is not registered in any coordinator — triggers
/// EstateNotOpen on all verb calls. Uses a fixed non-zero UUID pattern
/// ([99u8; 16]) that no open call would ever produce.
pub(super) fn unregistered_handle() -> EstateHandle {
    EstateHandle {
        estate_uuid: [99u8; 16],
        zoom_window_low: 0,
        zoom_window_high: 100,
    }
}
use locus_kit::{
    drawer_store::DrawerStore, drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::OwnerCredentials,
};

/// The fixed clock in epoch milliseconds, the unit every verb and the
/// in-memory store take.
pub(super) const NOW: i64 = 1_700_000_000_000;

pub(super) fn open_one() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord
        .open(store, OwnerCredentials::new("owner"), 0, 100)
        .expect("open");
    (coord, handle)
}

/// Capture a drawer to anchor KG facts to.
///
/// A fact inherits its source drawer's sensitivity, so `source_drawer_id` must
/// name a drawer that exists — an id resolving to nothing fails the write.
pub(super) fn anchor_drawer(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
) -> locus_kit::drawer::Drawer {
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::CaptureFrame;
    let frame = CaptureFrame::new(
        "kg fact anchor",
        CaptureChannel::Typed,
        "test-room",
        LatticeAnchor::udc("0"),
        "test-agent",
        "test-embed-v1",
    );
    coord.capture(handle, frame, NOW).expect("capture anchor drawer")
}
