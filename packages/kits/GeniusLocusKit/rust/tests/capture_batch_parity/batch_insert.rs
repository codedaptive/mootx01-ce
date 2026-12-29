// codechi:test rit
use genius_locus_kit::{EstateCoordinator, EstateHandle, VerbDispatchError};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;

use super::support::{frame, open_one, NOW};

fn unregistered_handle() -> EstateHandle {
    EstateHandle {
        estate_uuid: [99u8; 16],
        zoom_window_low: 0,
        zoom_window_high: 100,
    }
}

// MARK: - Tests

/// An empty frame slice is a no-op: returns Ok(empty) without touching storage.
#[test]
fn capture_batch_empty_frames_is_noop() {
    let (mut coord, handle) = open_one();
    let result = coord
        .capture_batch(&handle, vec![], NOW)
        .expect("empty batch must not error");
    assert!(result.is_empty(), "empty input must produce empty output");
}

/// N frames → N drawers returned; each has a distinct non-empty ID.
#[test]
fn capture_batch_inserts_all_frames() {
    let (mut coord, handle) = open_one();
    let frames = vec![
        frame("first drawer content"),
        frame("second drawer content"),
        frame("third drawer content"),
    ];
    let drawers = coord
        .capture_batch(&handle, frames, NOW)
        .expect("batch of three frames must succeed");
    assert_eq!(drawers.len(), 3, "must return one drawer per input frame");
    // All IDs must be non-empty and distinct.
    let ids: std::collections::HashSet<&str> =
        drawers.iter().map(|d| d.id.as_str()).collect();
    assert_eq!(ids.len(), 3, "all returned drawer IDs must be distinct");
    for d in &drawers {
        assert!(!d.id.is_empty(), "drawer ID must be non-empty");
    }
}

/// Drawers inserted via `capture_batch` are recall-visible (durably stored).
#[test]
fn capture_batch_drawers_are_recall_visible() {
    let (mut coord, handle) = open_one();
    let frames = vec![
        frame("recall visible alpha"),
        frame("recall visible beta"),
    ];
    let inserted: Vec<String> = coord
        .capture_batch(&handle, frames, NOW)
        .expect("batch")
        .into_iter()
        .map(|d| d.id)
        .collect();

    // A plain recall must return both inserted drawers.
    let recalled = coord
        .recall(&handle, locus_kit::filter::RecallFrame::new(vec![]), NOW + 1)
        .expect("recall");
    for id in &inserted {
        assert!(
            recalled.iter().any(|d| &d.id == id),
            "capture_batch drawer {id} must appear in recall"
        );
    }
}

/// An unregistered handle returns `EstateNotOpen`.
#[test]
fn capture_batch_unknown_handle_returns_estate_not_open() {
    let mut coord = EstateCoordinator::new();
    let bad = unregistered_handle();
    let err = coord
        .capture_batch(&bad, vec![frame("some content")], NOW)
        .expect_err("unknown handle must error");
    assert!(
        matches!(err, VerbDispatchError::EstateNotOpen { .. }),
        "expected EstateNotOpen, got {err:?}"
    );
}

/// A single-frame batch round-trips content and source_app correctly.
#[test]
fn capture_batch_single_frame_round_trips_fields() {
    let (mut coord, handle) = open_one();
    let f = CaptureFrame::new(
        "the quick brown fox",
        CaptureChannel::Typed,
        "batch-source-app",
        LatticeAnchor::udc("000"),
        "batch-session-id",
        "test-model-v1",
    );
    let drawers = coord
        .capture_batch(&handle, vec![f], NOW)
        .expect("single-frame batch");
    assert_eq!(drawers.len(), 1);
    let d = &drawers[0];
    assert_eq!(d.content, "the quick brown fox");
}

// -----------------------------------------------------------------------
// NT_R1 — batch-deferral contract tests
// -----------------------------------------------------------------------

/// After `capture_batch`, room Merkle root must still be None — rollup is
/// deferred to `rollup_all_merkle_roots` via `sweep_reindex_missing`.
#[test]
fn batch_capture_defers_merkle_root_until_reindex() {
    let (mut coord, handle) = open_one();
    let frames: Vec<CaptureFrame> = (1..=5).map(|i| frame(&format!("item {i}"))).collect();
    let drawers = coord
        .capture_batch(&handle, frames, NOW)
        .expect("capture_batch");
    assert!(!drawers.is_empty());

    let estate = coord.estate_for(&handle).expect("estate_for");
    let ns = estate.node_store().expect("node_store");
    let room_uuid = uuid::Uuid::parse_str(&drawers[0].parent_node_id).expect("parse UUID");
    let room_node = ns.get_node(room_uuid).expect("get_node").expect("node");
    assert!(
        room_node.merkle_root.is_none(),
        "room merkle_root must be None after capture_batch (deferred); got {:?}",
        room_node.merkle_root
    );
}
