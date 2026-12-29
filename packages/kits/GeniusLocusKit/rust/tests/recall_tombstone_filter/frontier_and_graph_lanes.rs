// codechi:test rit
use genius_locus_kit::recall::RecallEvidencePath;

use super::support::{NOW, DAY, provision_glk_estate, frame, tombstone, browse_request, tunnel_frame};

// MARK: - Locus frontier cut

/// A browse (no question) of the locus lane returns the frontier's N live rows
/// when one of N+1 drawers is tombstoned in CorpusKit. The tombstoned drawer is
/// the browse head (the newest `event_time`), so it sits inside the cut. The
/// live drawers outnumber N, so a filter applied after the cut leaves N-1.
///
/// The frame scan in `recall_fetch::run` drops tombstoned rows before the
/// frontier cut, so the frontier fills with N live rows. A filter placed after
/// the cut would leave N-1 and fail this test.
#[test]
// slow: 65 browse rows cross the 64-row frontier so a tombstoned head must be replaced by a live row beyond the cut.
fn browse_frontier_fills_to_n_live_after_tombstone() {
    const N: usize = 64;
    let (coord, handle, storage) = provision_glk_estate();
    // Distinct event times, rising with the index: the browse head is the
    // last drawer filed. `event_time` orders the browse, not the capture clock.
    let mut ids = Vec::new();
    for i in 0..=N {
        let mut row = frame(&format!("browse row {i:03}"), "tombstone-filter");
        row.event_time = Some(NOW + i as i64);
        ids.push(coord.capture(&handle, row, NOW).expect("capture").id);
    }
    let head = ids[N].clone();

    let before: Vec<String> = coord
        .recall_scored(&handle, browse_request(100, N), NOW + 1)
        .expect("recall before tombstone")
        .hits
        .into_iter()
        .map(|h| h.id)
        .collect();
    assert!(before.contains(&head), "the head is inside the browse cut before the tombstone");

    tombstone(&head, &storage);
    // A tombstone written straight to CorpusKit moves no recall generation, so a
    // filler capture forces a fresh fetch. Its `event_time` is older than every
    // browse row, so it never enters the cut.
    let mut filler = frame("filler row", "tombstone-filter");
    filler.event_time = Some(NOW - DAY);
    coord.capture(&handle, filler, NOW).expect("capture filler");

    let live: Vec<String> = coord
        .recall_scored(&handle, browse_request(100, N), NOW + 1)
        .expect("recall after tombstone")
        .hits
        .into_iter()
        .map(|h| h.id)
        .collect();
    assert!(!live.contains(&head), "the tombstoned browse head is absent: {live:?}");
    assert_eq!(live.len(), N, "the frontier of {N} fills with {N} live rows, got {}", live.len());
}

// MARK: - Graph lane

/// The graph lane's per-anchor expansion takes at most 32 neighbours
/// (`GRAPH_EXPANSION_PER_SOURCE_CAP`, `recall_plan.rs`), in filed order. The
/// tombstone filter runs before the caps in `recall_fetch::run`, so a tombstoned
/// neighbour takes no slot. The anchor's first tunnel leads to a CorpusKit-
/// tombstoned target, and the live target filed 33rd is kept because that slot
/// is free. The tombstoned target is the one the graph lane must drop; the live
/// target is the one it must keep.
///
/// The newest 64 rows fill the browse frontier, so every target is older than
/// the frontier and reaches the recall only through the graph lane. The
/// `LocusGraph` assertion checks that the live target arrived by a tunnel.
///
/// A filter placed after the caps would spend a slot on the tombstoned target and
/// cut the live target, so this test would fail.
#[test]
// slow: 64 newer frontier rows keep 33 targets graph-only; the live target lies beyond the 32-neighbour cap.
fn graph_lane_keeps_live_target_after_tombstoned_neighbour() {
    // Mirrors GRAPH_EXPANSION_PER_SOURCE_CAP = 32 in recall_plan.rs.
    const PER_SOURCE_CAP: usize = 32;
    let (coord, handle, storage) = provision_glk_estate();

    let mut anchor_row = frame("graph anchor row", "tombstone-filter");
    anchor_row.event_time = Some(NOW + 1_000);
    let anchor = coord.capture(&handle, anchor_row, NOW).expect("capture anchor").id;
    for j in 0..63 {
        let mut row = frame(&format!("newer filler {j:02}"), "tombstone-filter");
        row.event_time = Some(NOW + 500 + j);
        coord.capture(&handle, row, NOW).expect("capture filler");
    }

    // Targets are older than the frontier. Index 0 is the tombstoned one, and
    // index PER_SOURCE_CAP is the live one, filed after the 32 slots fill.
    let mut targets: Vec<String> = Vec::new();
    for k in 0..=PER_SOURCE_CAP {
        let mut row = frame(&format!("graph target {k:02}"), "tombstone-filter");
        row.event_time = Some(NOW - 1_000 + k as i64);
        targets.push(coord.capture(&handle, row, NOW).expect("capture target").id);
    }
    let estate = coord.estate_for(&handle).expect("estate");
    for (k, target) in targets.iter().enumerate() {
        estate
            .capture_tunnel(tunnel_frame(&anchor, target, "graph-cap-link"), NOW + 10 + k as i64)
            .expect("capture tunnel");
    }
    let tombstoned = targets[0].clone();
    let live = targets[PER_SOURCE_CAP].clone();

    let before = coord
        .recall_scored(&handle, browse_request(100, 64), NOW + 100)
        .expect("recall before tombstone");
    assert!(
        before.hits.iter().any(|h| h.id == tombstoned),
        "precondition: the graph lane reaches the first target before the tombstone"
    );

    tombstone(&tombstoned, &storage);
    // A tombstone written straight to CorpusKit moves no recall generation. This
    // filler is older than every browse row, so it neither enters the frontier
    // nor becomes an anchor.
    let mut filler = frame("filler row", "tombstone-filter");
    filler.event_time = Some(NOW - 5_000);
    coord.capture(&handle, filler, NOW).expect("capture filler");

    let after = coord
        .recall_scored(&handle, browse_request(100, 64), NOW + 100)
        .expect("recall after tombstone");
    assert!(
        after.hits.iter().all(|h| h.id != tombstoned),
        "the tombstoned graph target is absent"
    );
    let live_hit = after
        .hits
        .iter()
        .find(|h| h.id == live)
        .unwrap_or_else(|| panic!("the live target filed after the cap is recalled"));
    assert!(
        live_hit.sources.contains(&RecallEvidencePath::LocusGraph),
        "the live target arrived by a tunnel: {:?}",
        live_hit.sources
    );
}
