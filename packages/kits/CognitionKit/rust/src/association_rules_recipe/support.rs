//! Test setup for association_rules_recipe: the fixtures and helpers its tests share.

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_operational::{CaptureChannel, ContentKind};
use locus_kit::filter::RecallFrame;
use substrate_ml::apriori_mining::AprioriThresholds;
use substrate_ml::association_rule_mining::MiningThresholds;
use std::sync::Arc;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, HydrationLevel, Ordering};
use locus_kit::frames::CaptureFrame;

pub(super) const NOW: i64 = 1_700_000_000;

pub(super) fn coord_with_estate() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    // InMemoryDrawerStore::new allocates InMemoryStorage internally.
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let h = coord
        .open(store, OwnerCredentials::new("owner"), 0, 100)
        .unwrap();
    (coord, h)
}

pub(super) fn capture_drawer(
    coord: &EstateCoordinator,
    h: &EstateHandle,
    room: &str,
    kind: ContentKind,
    channel: CaptureChannel,
) {
    let mut frame = CaptureFrame::new(
        "content",
        channel,
        room,
        LatticeAnchor::udc("0"),
        "test",
        "test-v1",
    );
    frame.kind = kind;
    coord.capture(h, frame, NOW).unwrap();
}

pub(super) fn unconfirmed() -> RecallFrame {
    let mut f = RecallFrame::new(vec![Filter::Unconfirmed]);
    f.hydration_level = HydrationLevel::Structured;
    f.ordering = Ordering::ByEventTimeDesc;
    f
}

pub(super) fn zero_thresholds() -> MiningThresholds {
    MiningThresholds::new(0.0, 0.0)
}

pub(super) fn zero_apriori_thresholds() -> AprioriThresholds {
    AprioriThresholds::new(0.0, 0.0, 0.0, 4)
}
