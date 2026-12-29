//! Test setup for drift_recipe: the fixtures and helpers its tests share.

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

pub(super) const SPLIT: i64 = 1_500;

pub(super) fn coord_with_parent() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(1_000, None).unwrap());
    let h = coord
        .open(store, OwnerCredentials::new("owner"), 0, 100)
        .unwrap();
    (coord, h)
}

pub(super) fn capture_at(coord: &EstateCoordinator, h: &EstateHandle, room: &str, when: i64) {
    let frame = CaptureFrame::new(
        "content",
        CaptureChannel::Typed,
        room,
        LatticeAnchor::udc("0"),
        "alice",
        "test-v1",
    );
    coord.capture(h, frame, when).unwrap();
}

/// Capture with an explicit `event_time` different from `now` (the ingest
/// clock). Used to verify that the drift recipe splits on `event_time`, not
/// `filed_at`.
pub(super) fn capture_with_event_time(
    coord: &EstateCoordinator,
    h: &EstateHandle,
    room: &str,
    event_time: i64,
    filed_at: i64,
) {
    let mut frame = CaptureFrame::new(
        "content",
        CaptureChannel::Typed,
        room,
        LatticeAnchor::udc("0"),
        "alice",
        "test-v1",
    );
    // Set explicit event_time so the substrate uses it rather than `now`.
    // Drawer.event_time = frame.event_time.unwrap_or(now).
    frame.event_time = Some(event_time);
    coord.capture(h, frame, filed_at).unwrap();
}

pub(super) fn all() -> RecallFrame {
    let mut f = RecallFrame::new(vec![Filter::Unconfirmed]);
    f.hydration_level = HydrationLevel::Structured;
    f.ordering = Ordering::ByEventTimeDesc;
    f
}
