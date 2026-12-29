//! Test setup for grounded_synthesis: the fixtures and helpers its tests share.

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

pub(super) const NOW: i64 = 1_700_000_000;

/// Empty node-name map for tests — no display-name resolution needed.
pub(super) fn empty_names() -> std::collections::HashMap<String, (String, String)> {
    std::collections::HashMap::new()
}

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
            "study",
            LatticeAnchor::udc("0"),
            "alice",
            "test-v1",
        );
        coord.capture(&h, frame, NOW).unwrap();
    }
    (coord, h)
}

pub(super) fn unconfirmed() -> RecallFrame {
    let mut f = RecallFrame::new(vec![Filter::Unconfirmed]);
    // Structured on purpose: the recipe must OVERRIDE this to Full
    // internally (synthesis reads bodies). Exercises the override path.
    f.hydration_level = HydrationLevel::Structured;
    f.ordering = Ordering::ByEventTimeDesc;
    f
}
