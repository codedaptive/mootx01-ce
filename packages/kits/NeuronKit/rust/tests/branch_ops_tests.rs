// codechi:test rit
//! Branch operations forward the caller's instant for snapshot, promotion, and merge rows.

use std::sync::Arc;

use genius_locus_kit::branches::BranchId;
use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, HydrationLevel, RecallFrame};
use locus_kit::frames::CaptureFrame;

use neuron_kit::branch_ops::{derive_branch, merge_drawers, promote_branch};

const NOW: i64 = 1_700_000_000_000;

/// Open an empty parent estate on a fresh coordinator and return both.
fn open_parent() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).expect("in-memory store"));
    let handle = coord
        .open(store, OwnerCredentials::new("owner"), 0, 100)
        .expect("open the parent estate");
    (coord, handle)
}

/// Capture one row with `content` onto the branch and return the new row's id.
/// Setup only: the write goes through the branch handle, not through a branch_ops forward.
fn capture_on_branch(coord: &EstateCoordinator, branch_id: BranchId, content: &str) -> String {
    let frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "study",
        LatticeAnchor::udc("0"),
        "alice",
        "test-v1",
    );
    coord
        .branch_handle_for(branch_id)
        .expect("setup: the branch is tracked")
        .capture(frame, NOW)
        .expect("setup: a capture onto an Active branch lands")
        .id
}

/// Derivation re-captures snapshot rows at the supplied instant, not the parent's capture time.
#[test]
fn derive_branch_stamps_snapshot_rows_with_given_now() {
    let (mut coord, h) = open_parent();
    let frame = CaptureFrame::new(
        "snapshot-row",
        CaptureChannel::Typed,
        "study",
        LatticeAnchor::udc("0"),
        "alice",
        "test-v1",
    );
    coord.capture(&h, frame, NOW).expect("setup: capture a parent row");
    let derived_now = NOW + 86_400_000;

    let bid = derive_branch(&mut coord, "snapshot-time", &h, derived_now)
        .expect("derive a branch at the later instant");
    let rows = coord
        .branch_handle_for(bid)
        .expect("the derived branch is tracked")
        .recall(derived_now);
    assert_eq!(rows.len(), 1, "the branch holds the parent snapshot row");
    assert_eq!(
        rows[0].filed_at, derived_now,
        "the snapshot row is filed at the supplied derivation instant"
    );
    assert_eq!(rows[0].event_time, NOW, "derivation preserves the source event time");
}

/// Promotion files parent rows at the supplied instant, not the earlier branch capture time.
#[test]
fn promote_branch_stamps_promoted_rows_with_given_now() {
    let (mut coord, h) = open_parent();
    let bid = derive_branch(&mut coord, "promote-time", &h, NOW).expect("derive a branch");
    capture_on_branch(&coord, bid, "promoted-row");
    let promoted_now = NOW + 86_400_000;

    let promoted = promote_branch(&mut coord, bid, &h, promoted_now)
        .expect("promote a branch at the later instant");
    assert_eq!(promoted, 1, "one row is promoted");
    let mut frame = RecallFrame::new(vec![Filter::Unconfirmed]);
    frame.hydration_level = HydrationLevel::Full;
    let rows: Vec<Drawer> = coord.recall(&h, frame, promoted_now).expect("recall the parent");
    assert_eq!(rows.len(), 1, "the parent holds the promoted row");
    assert_eq!(rows[0].content, "promoted-row");
    assert_eq!(
        rows[0].filed_at, promoted_now,
        "the promoted row is filed at the supplied promotion instant"
    );
    assert_eq!(rows[0].event_time, NOW, "promotion preserves the source event time");
}

/// Merging files parent rows at the supplied instant, not the earlier branch capture time.
#[test]
fn merge_drawers_stamps_merged_rows_with_given_now() {
    let (mut coord, h) = open_parent();
    let bid = derive_branch(&mut coord, "merge-time", &h, NOW).expect("derive a branch");
    let row_id = capture_on_branch(&coord, bid, "merged-row");
    let merged_now = NOW + 86_400_000;

    let report = merge_drawers(&mut coord, &[row_id.clone()], bid, &h, merged_now)
        .expect("merge a drawer at the later instant");
    assert_eq!(report.merged, vec![row_id], "the requested row is merged");
    let mut frame = RecallFrame::new(vec![Filter::Unconfirmed]);
    frame.hydration_level = HydrationLevel::Full;
    let rows: Vec<Drawer> = coord.recall(&h, frame, merged_now).expect("recall the parent");
    assert_eq!(rows.len(), 1, "the parent holds the merged row");
    assert_eq!(rows[0].content, "merged-row");
    assert_eq!(
        rows[0].filed_at, merged_now,
        "the merged row is filed at the supplied merge instant"
    );
    assert_eq!(rows[0].event_time, NOW, "merging preserves the source event time");
}
