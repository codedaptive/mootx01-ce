//! Test setup for mind_overlap_recipe: the fixtures and helpers its tests share.

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use locus_kit::filter::RecallFrame;
use std::sync::Arc;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, HydrationLevel, Ordering};
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use uuid::Uuid;

pub(super) const NOW: i64 = 1_700_000_000;

// Fixed UUID per estate so the shared family + DP seed are deterministic
// (the Laplace noise is seeded from the estate UUIDs — random UUIDs would
// make the noise, and the test, flaky). Uses `with_storage` to pin the
// estate UUID.
pub(super) fn open_estate(coord: &mut EstateCoordinator, uuid: [u8; 16]) -> EstateHandle {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::from_bytes(uuid)));
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::with_storage(storage, NOW, None).unwrap());
    coord
        .open(store, OwnerCredentials::new("owner"), 0, 100)
        .unwrap()
}

// The fingerprint encodes the LATTICE anchor (concept block), structure,
// and channel — not raw text. So two estates are "convergent" when they
// share lattice anchors, "divergent" when they don't; `udc` is what makes
// the comparison meaningful.
pub(super) fn capture(coord: &EstateCoordinator, h: &EstateHandle, content: &str, room: &str, udc: &str) {
    let frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        room,
        LatticeAnchor::udc(udc),
        "alice",
        "test-v1",
    );
    coord.capture(h, frame, NOW).unwrap();
}

pub(super) fn all() -> RecallFrame {
    let mut f = RecallFrame::new(vec![Filter::Unconfirmed]);
    f.hydration_level = HydrationLevel::Structured;
    f.ordering = Ordering::ByEventTimeDesc;
    f
}
