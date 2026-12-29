// test_support.rs — shared fixtures for the branch unit tests: seeded
// coordinators, branch captures and full-hydration recall frames.

use std::sync::Arc;

use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};
use locus_kit::frames::CaptureFrame;

use crate::coordinator::EstateCoordinator;
use crate::handle::EstateHandle;

use super::BranchId;

/// A capture instant in epoch milliseconds (2023-11-14T22:13:20Z), the unit
/// every `now` in this module takes (LocusKit `drawer.rs` `filed_at`).
pub(super) const NOW: i64 = 1_700_000_000_000;

/// Build a coordinator with one open parent estate seeded with the given
/// row contents. Returns (coordinator, parent handle).
pub(super) fn coord_with_parent(contents: &[&str]) -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    // InMemoryDrawerStore::new allocates InMemoryStorage internally.
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord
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
        // Branch snapshots inspect source rows, not SSC facts or the wing lexicon.
        coord.estate_for(&handle).unwrap().capture(frame, NOW).unwrap();
    }
    (coord, handle)
}

pub(super) fn branch_capture(coord: &EstateCoordinator, branch_id: BranchId, content: &str) -> String {
    let frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "study",
        LatticeAnchor::udc("0"),
        "bob",
        "test-v1",
    );
    coord
        .branch_handle_for(branch_id)
        .unwrap()
        .capture(frame, NOW)
        .unwrap()
        .id
}

pub(super) fn all_frame() -> RecallFrame {
    // .full hydration: these branch tests recall drawers and re-file their
    // content (promote / merge), so the content body must be loaded — a
    // .structured recall returns content == "" (spec § 7.3).
    let mut f = RecallFrame::new(vec![Filter::Unconfirmed]);
    f.hydration_level = HydrationLevel::Full;
    f.ordering = Ordering::ByEventTimeDesc;
    f
}

/// Helper: open a fresh coordinator + estate, capture a wing-tagged row,
/// return (coordinator, handle). The coordinator carries the InMemory
/// node_store so resolve_node_names can walk wing→room.
pub(super) fn coord_with_wing_row(wing: &str, room: &str, content: &str) -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord
        .open(store, OwnerCredentials::new("wing-integrity-owner"), 0, 100)
        .unwrap();
    let mut frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        room,
        LatticeAnchor::udc("000"),
        "wing-integrity-agent",
        "test-model-v1",
    );
    frame.wing = Some(wing.to_owned());
    coord.capture(&handle, frame, NOW).unwrap();
    (coord, handle)
}

/// Recall all rows in an estate whose wing matches `wing_name`.
pub(super) fn recall_in_wing(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    wing_name: &str,
) -> Vec<locus_kit::drawer::Drawer> {
    let mut frame = RecallFrame::new(vec![Filter::Unconfirmed, Filter::InWing(wing_name.to_owned())]);
    frame.hydration_level = HydrationLevel::Full;
    coord.recall(handle, frame, NOW).unwrap()
}
