//! Test setup for theme_weather_recipe: the fixtures and helpers its tests share.

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use locus_kit::filter::RecallFrame;
use std::sync::Arc;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, HydrationLevel, Ordering};
use locus_kit::frames::CaptureFrame;

pub(super) const HALF_LIFE: f64 = 2_000.0;

pub(super) const NOW: i64 = 10_000;

pub(super) fn coord_with_parent() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    // InMemoryDrawerStore::new allocates InMemoryStorage internally.
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(1, None).unwrap());
    let h = coord
        .open(store, OwnerCredentials::new("owner"), 0, 100)
        .unwrap();
    (coord, h)
}

pub(super) fn capture_at(
    coord: &EstateCoordinator,
    h: &EstateHandle,
    room: &str,
    when: i64,
) -> Drawer {
    let frame = CaptureFrame::new(
        "content",
        CaptureChannel::Typed,
        room,
        LatticeAnchor::udc("0"),
        "alice",
        "test-v1",
    );
    coord.capture(h, frame, when).unwrap()
}

pub(super) fn all() -> RecallFrame {
    let mut f = RecallFrame::new(vec![Filter::Unconfirmed]);
    f.hydration_level = HydrationLevel::Structured;
    f.ordering = Ordering::ByEventTimeDesc;
    f
}
