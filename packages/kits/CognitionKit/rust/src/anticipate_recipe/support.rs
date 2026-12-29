//! Test setup for anticipate_recipe: the fixtures and helpers its tests share.

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use locus_kit::filter::RecallFrame;
use std::sync::Arc;
use locus_kit::drawer_operational::{CaptureChannel, ContentKind};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, HydrationLevel, Ordering};
use locus_kit::frames::CaptureFrame;

// NOW is the fixture instant the anticipate fixtures capture and recall at.
pub(super) const NOW: i64 = 1_700_000_000;
// NOW_MS is the same instant in epoch milliseconds, the unit `mutate_at` takes.
pub(super) const NOW_MS: i64 = NOW * 1_000;

pub(super) fn coord_with_parent() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    // InMemoryDrawerStore::new allocates InMemoryStorage internally.
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let h = coord
        .open(store, OwnerCredentials::new("owner"), 0, 100)
        .unwrap();
    (coord, h)
}

pub(super) fn capture(
    coord: &EstateCoordinator,
    h: &EstateHandle,
    channel: CaptureChannel,
    kind: ContentKind,
) -> String {
    let mut frame = CaptureFrame::new(
        "content",
        channel,
        "study",
        LatticeAnchor::udc("0"),
        "alice",
        "test-v1",
    );
    frame.kind = kind;
    coord.capture(h, frame, NOW).unwrap().id
}

pub(super) fn all() -> RecallFrame {
    let mut f = RecallFrame::new(vec![Filter::Unconfirmed]);
    f.hydration_level = HydrationLevel::Structured;
    f.ordering = Ordering::ByEventTimeDesc;
    f
}
