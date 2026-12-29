//! Test setup for formal_concepts_recipe: the fixtures and helpers its tests share.

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_operational::{CaptureChannel, ContentKind};
use locus_kit::filter::RecallFrame;
use substrate_ml::formal_concept_analysis::BoundedConceptMiner;
use std::sync::Arc;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, HydrationLevel, Ordering};
use locus_kit::frames::CaptureFrame;

pub(super) const NOW: i64 = 1_700_000_000;

pub(super) fn coord_with_estate() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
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
) -> Drawer {
    let mut frame = CaptureFrame::new(
        "content",
        channel,
        room,
        LatticeAnchor::udc("0"),
        "test",
        "test-v1",
    );
    frame.kind = kind;
    coord.capture(h, frame, NOW).unwrap()
}

pub(super) fn unconfirmed() -> RecallFrame {
    let mut f = RecallFrame::new(vec![Filter::Unconfirmed]);
    f.hydration_level = HydrationLevel::Structured;
    f.ordering = Ordering::ByEventTimeDesc;
    f
}

pub(super) fn default_miner() -> BoundedConceptMiner {
    BoundedConceptMiner::new(1, 8, 10)
}

/// Capture with explicit filing facets, sensitivity, and lattice anchor,
/// and return the captured Drawer. Trust stays at the capture default
/// (Verbatim). Non-default trust is tested by building a Drawer directly
/// (see CK-FA-7).
pub(super) fn capture_rich(
    coord: &EstateCoordinator,
    h: &EstateHandle,
    room: &str,
    kind: ContentKind,
    channel: CaptureChannel,
    sensitivity: AdjectiveSensitivity,
    anchor: LatticeAnchor,
) -> Drawer {
    let mut frame = CaptureFrame::new("content", channel, room, anchor, "test", "test-v1");
    frame.kind = kind;
    frame.sensitivity = sensitivity;
    coord.capture(h, frame, NOW).unwrap()
}

pub(super) fn unconfirmed_at_most(ceiling: AdjectiveSensitivity) -> RecallFrame {
    let mut f = RecallFrame::new(vec![
        Filter::Unconfirmed,
        Filter::SensitivityAtMost(ceiling),
    ]);
    f.hydration_level = HydrationLevel::Structured;
    f.ordering = Ordering::ByEventTimeDesc;
    f
}
