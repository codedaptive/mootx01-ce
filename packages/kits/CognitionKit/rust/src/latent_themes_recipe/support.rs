//! Test setup for latent_themes_recipe: the fixtures and helpers its tests share.

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use locus_kit::filter::RecallFrame;
use neuron_kit::LatentThemes;
use std::sync::Arc;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::{CaptureChannel, ContentKind};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, HydrationLevel, Ordering};
use locus_kit::frames::CaptureFrame;

pub(super) const NOW: i64 = 1_700_000_000;

pub(super) fn coord_with_parent() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let h = coord
        .open(store, OwnerCredentials::new("owner"), 0, 100)
        .unwrap();
    (coord, h)
}

pub(super) fn capture(
    coord: &EstateCoordinator,
    h: &EstateHandle,
    room: &str,
    kind: ContentKind,
    channel: CaptureChannel,
    sensitivity: AdjectiveSensitivity,
) -> Drawer {
    let mut frame = CaptureFrame::new(
        "content",
        channel,
        room,
        LatticeAnchor::udc("0"),
        "alice",
        "test-v1",
    );
    frame.kind = kind;
    frame.sensitivity = sensitivity;
    coord.capture(h, frame, NOW).unwrap()
}

pub(super) fn unconfirmed() -> RecallFrame {
    // Admits elevated rows too. Recall defaults to a Normal sensitivity ceiling,
    // which would drop the Elevated work regime.
    let mut f = RecallFrame::new(vec![
        Filter::Unconfirmed,
        Filter::SensitivityAtMost(AdjectiveSensitivity::Secret),
    ]);
    f.hydration_level = HydrationLevel::Structured;
    f.ordering = Ordering::ByEventTimeDesc;
    f
}

pub(super) fn dominant(t: &LatentThemes, label: &str) -> usize {
    t.loadings
        .iter()
        .find(|l| l.label == label)
        .unwrap()
        .dominant_theme
}
