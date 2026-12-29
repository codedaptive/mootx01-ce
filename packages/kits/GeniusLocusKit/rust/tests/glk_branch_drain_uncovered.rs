// codechi:test rit
//! GLK branch lifecycle, copy timestamps, and dreaming drain coverage.
//!
//! The branch cases exercise lifecycle guards and copy timestamps. See
//! GENIUSLOCUSKIT_SPEC.md B-11 and GENIUSLOCUSKIT_INTERFACE.md `GeniusLocusKitError`;
//! the drain contract is the doc of `drain_dreaming_items` in `rust/src/coordinator/drain_dreaming_items.rs`.
//! Swift twins are in
//! `Tests/GeniusLocusKitTests/GLKNeuronUncoveredTests.swift`.

use std::collections::BTreeSet;
use std::sync::Arc;

use genius_locus_kit::branches::{BranchError, BranchId, BranchStatus};
use genius_locus_kit::recall::{GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin};
use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, HydrationLevel, RecallFrame};
use locus_kit::frames::CaptureFrame;
use uuid::Uuid;

const NOW_MS: i64 = 1_720_000_000_000;
const LATER_MS: i64 = 1_720_086_400_000;

fn open_one() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW_MS, None).unwrap());
    let handle = coord.open(store, OwnerCredentials::new("test-owner"), 0, 100).unwrap();
    (coord, handle)
}

fn cap_frame(content: &str) -> CaptureFrame {
    CaptureFrame::new(content, CaptureChannel::Typed, "study", LatticeAnchor::udc("0"), "test-owner", "test-v1")
}

fn capture_on_branch(coord: &EstateCoordinator, branch_id: BranchId, content: &str) -> String {
    coord.branch_handle_for(branch_id).unwrap().capture(cap_frame(content), NOW_MS).unwrap().id
}

fn parent_rows(coord: &EstateCoordinator, handle: &EstateHandle, now: i64) -> Vec<Drawer> {
    let mut frame = RecallFrame::new(vec![Filter::Unconfirmed]);
    frame.hydration_level = HydrationLevel::Full;
    coord.recall(handle, frame, now).unwrap()
}

fn parent_contents(coord: &EstateCoordinator, handle: &EstateHandle) -> Vec<String> {
    let mut contents: Vec<_> = parent_rows(coord, handle, NOW_MS).into_iter().map(|row| row.content).collect();
    contents.sort();
    contents
}

fn capture_drawers(coord: &mut EstateCoordinator, handle: &EstateHandle) -> Vec<String> {
    (0..3).map(|i| coord.capture(handle, cap_frame(&format!("dreaming-row-{i}")), NOW_MS).unwrap().id).collect()
}

fn external_recall_request() -> GLKRecallRequest {
    GLKRecallRequest::new(RecallFrame::new(vec![Filter::Unconfirmed]), GLKRecallMode::LocusOnly,
        GLKRecallScoring::Raw, 50, RecallFallbackPolicy::FailClosed, RecallOrigin::External)
}

/// SPEC B-11 (`branchNotActive`); INTERFACE `GeniusLocusKitError`. Swift: promoteBranchRefusesTerminalBranch.
#[test]
fn promote_branch_refuses_terminal_branch() {
    let (mut coord, h) = open_one();
    let bid = coord.glk_derive_branch("promote-terminal", &h, NOW_MS).unwrap();
    capture_on_branch(&coord, bid, "promoted-row");
    assert_eq!(coord.glk_promote_branch(bid, &h, NOW_MS).unwrap(), 1);

    match coord.glk_promote_branch(bid, &h, NOW_MS).unwrap_err() {
        BranchError::NotActive { branch_id, status } => {
            assert_eq!(branch_id, bid);
            assert_eq!(status, BranchStatus::Won);
        }
        other => panic!("expected NotActive, got {other:?}"),
    }
    assert_eq!(parent_contents(&coord, &h), vec!["promoted-row"]);
}

/// SPEC B-11 (`branchNotActive`); INTERFACE `GeniusLocusKitError`. Swift: mergeDrawersRefusesTerminalBranch.
#[test]
fn merge_drawers_refuses_terminal_branch() {
    let (mut coord, h) = open_one();
    let bid = coord.glk_derive_branch("merge-terminal", &h, NOW_MS).unwrap();
    let row = capture_on_branch(&coord, bid, "promoted-row");
    assert_eq!(coord.glk_promote_branch(bid, &h, NOW_MS).unwrap(), 1);

    match coord.glk_merge_drawers(&[row], bid, &h, NOW_MS).unwrap_err() {
        BranchError::NotActive { branch_id, status } => {
            assert_eq!(branch_id, bid);
            assert_eq!(status, BranchStatus::Won);
        }
        other => panic!("expected NotActive, got {other:?}"),
    }
    assert_eq!(parent_contents(&coord, &h), vec!["promoted-row"]);
}

/// SPEC B-11 (`branchNotTracked`); INTERFACE `GeniusLocusKitError`. Swift: mergeDrawersRefusesUntrackedBranch.
/// No promote-untracked twin is needed here: `br6_discard_and_not_tracked_guard` in `rust/src/branches/lifecycle_tests.rs` covers it.
#[test]
fn merge_drawers_refuses_untracked_branch() {
    let (mut coord, h) = open_one();
    let bid = Uuid::from_u128(0x286);
    match coord.glk_merge_drawers(&["unknown-row".to_string()], bid, &h, NOW_MS).unwrap_err() {
        BranchError::NotTracked { branch_id } => assert_eq!(branch_id, bid),
        other => panic!("expected NotTracked, got {other:?}"),
    }
    assert_eq!(parent_contents(&coord, &h), Vec::<String>::new());
}

/// SPEC B-11. Swift: promoteBranchStampsPromotedRowsWithGivenNow.
#[test]
fn promote_branch_stamps_promoted_rows_with_given_now() {
    let (mut coord, h) = open_one();
    let bid = coord.glk_derive_branch("promote-time", &h, NOW_MS).unwrap();
    capture_on_branch(&coord, bid, "promoted-row");
    assert_eq!(coord.glk_promote_branch(bid, &h, LATER_MS).unwrap(), 1);

    let rows = parent_rows(&coord, &h, LATER_MS);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].content, "promoted-row");
    assert_eq!(rows[0].filed_at, 1_720_086_400_000);
    assert_eq!(rows[0].event_time, 1_720_000_000_000);
}

/// SPEC B-11. Swift: mergeDrawersStampsMergedRowsWithGivenNow.
#[test]
fn merge_drawers_stamps_merged_rows_with_given_now() {
    let (mut coord, h) = open_one();
    let bid = coord.glk_derive_branch("merge-time", &h, NOW_MS).unwrap();
    let row_id = capture_on_branch(&coord, bid, "merged-row");
    let report = coord.glk_merge_drawers(std::slice::from_ref(&row_id), bid, &h, LATER_MS).unwrap();
    assert_eq!(report.merged, vec![row_id]);

    let rows = parent_rows(&coord, &h, LATER_MS);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].content, "merged-row");
    assert_eq!(rows[0].filed_at, 1_720_086_400_000);
    assert_eq!(rows[0].event_time, 1_720_000_000_000);
}

/// `drain_dreaming_items` in `rust/src/coordinator/drain_dreaming_items.rs`. Swift: drainDreamingItemsDrainsOnce. Reclaim leaves a Done job consumed; a claim without Done would be reset and drained again.
#[test]
fn drain_dreaming_items_drains_once() {
    let (mut coord, h) = open_one();
    let captured: BTreeSet<_> = capture_drawers(&mut coord, &h).into_iter().collect();
    let result = coord.recall_scored(&h, external_recall_request(), NOW_MS).unwrap();
    let surfaced: BTreeSet<_> = result.hits.into_iter().filter_map(|hit| hit.drawer.map(|drawer| drawer.id)).collect();
    assert_eq!(captured.len(), 3);
    assert_eq!(surfaced, captured);
    assert_eq!(coord.dreaming_queue_pending_count(&h), Some(1));

    let windows = coord.drain_dreaming_items(&h, NOW_MS as f64 / 1000.0).unwrap();
    assert_eq!(windows.len(), 1);
    assert_eq!(windows[0].iter().cloned().collect::<BTreeSet<_>>(), surfaced);
    assert_eq!(windows[0].len(), 3);
    coord.reclaim_stale_dreaming_jobs(&h);
    assert_eq!(coord.dreaming_queue_pending_count(&h), Some(0));
    assert_eq!(coord.drain_dreaming_items(&h, NOW_MS as f64 / 1000.0), Ok(vec![]));
}
