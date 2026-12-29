// Shared setup for the non-drawer recall suites: a fresh estate, an
// unregistered handle and a drawer capture.

use std::sync::Arc;

use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::{
    drawer_operational::CaptureChannel,
    drawer_store::DrawerStore,
    drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::{LatticeAnchor, OwnerCredentials},
    frames::CaptureFrame,
};

pub(super) const NOW: i64 = 1_700_000_000;

/// Open a fresh in-memory estate in a new coordinator. Returns (coordinator, handle).
pub(super) fn open_one() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord
        .open(store, OwnerCredentials::new("owner"), 0, 100)
        .expect("open");
    (coord, handle)
}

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

/// Capture a drawer with the given content string and return its row ID.
/// Wing is "study", room convention is Typed/UDC-0. Uses `locus_kit::frames::CaptureFrame`
/// directly because the coordinator's internal `capture` method takes the LocusKit frame
/// (not the GLK-level re-export from `verbs/frames.rs`).
pub(super) fn capture_drawer(coord: &EstateCoordinator, handle: &EstateHandle, content: &str) -> String {
    let frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "study",
        LatticeAnchor::udc("0"),
        "test-agent",
        "test-model-v1",
    );
    coord
        .capture(handle, frame, NOW)
        .expect("capture drawer")
        .id
}
