// codechi:test rit
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::recall::RecallEvidencePath;

use super::support::{NOW, frame, browse_request, tunnel_frame, tombstoned_target_with_live_twin};
use super::failing_tombstones::{Fault, provision_glk_estate_with_failing_tombstones};

/// Failure rule on the frame scan. A browse's first tombstone read is the scan's.
/// When it fails, the scan admits no row: the browse is Ok, names
/// `corpus.tombstones`, and serves nothing. The scan read the live twin and the
/// filler, so a scan that keeps its rows after a failed read serves them.
#[test]
fn browse_scan_read_failure_admits_no_scanned_row() {
    let (coord, handle, _storage, armed, _target, _twin) = tombstoned_target_with_live_twin();

    armed.arm(Fault::Nth(1));
    let failed = coord.recall_scored(&handle, browse_request(50, 64), NOW + 1);
    let seen = armed.seen();
    armed.disarm();
    let failed = failed.expect("the browse is Ok when the scan's tombstone read fails");
    assert!(seen >= 1, "the scan read (ordinal 1) ran: seen={seen}");

    assert!(
        failed.hits.is_empty(),
        "a failed scan read admits no scanned row: {:?}",
        failed.hits.iter().map(|h| &h.id).collect::<Vec<_>>()
    );
    assert!(
        failed.degraded_stages.iter().any(|s| s == "corpus.tombstones"),
        "the failed stage is named: {:?}",
        failed.degraded_stages
    );
}

/// Failure rule at the candidate filter. A browse's second tombstone read is the
/// pool's, after the scan. When it fails, every candidate list empties: the
/// browse is Ok, names `corpus.tombstones`, and serves nothing. The scan's live
/// rows sit in the locus list until that filter runs, so a filter that keeps the
/// list after a failed read serves them.
#[test]
fn browse_pool_read_failure_empties_every_candidate_list() {
    let (coord, handle, _storage, armed, _target, _twin) = tombstoned_target_with_live_twin();

    armed.arm(Fault::Nth(2));
    let failed = coord.recall_scored(&handle, browse_request(50, 64), NOW + 1);
    let seen = armed.seen();
    armed.disarm();
    let failed = failed.expect("the browse is Ok when the pool's tombstone read fails");
    assert!(seen >= 2, "the pool read (ordinal 2, no tunnels in this browse) ran: seen={seen}");

    assert!(
        failed.hits.is_empty(),
        "a failed pool read empties every candidate list: {:?}",
        failed.hits.iter().map(|h| &h.id).collect::<Vec<_>>()
    );
    assert!(
        failed.degraded_stages.iter().any(|s| s == "corpus.tombstones"),
        "the failed stage is named: {:?}",
        failed.degraded_stages
    );
}

/// Failure rule on the graph lane. The graph expansion's tombstone read is the
/// browse's second read (the frame scan is the first). When it fails, the lane
/// admits no neighbour: the browse is Ok, names `corpus.tombstones`, and serves
/// no drawer reached through a tunnel. The targets are older than the frontier,
/// so only the graph lane can reach them.
#[test]
// slow: graph_targets_behind_anchor seeds 64 newer frontier rows so the three older targets are reached only by graph expansion.
fn graph_read_failure_admits_no_neighbour() {
    let (coord, handle, _storage, armed) = provision_glk_estate_with_failing_tombstones();
    let targets = graph_targets_behind_anchor(&coord, &handle);

    let before = coord
        .recall_scored(&handle, browse_request(100, 64), NOW + 100)
        .expect("browse before the failure");
    assert!(
        before.hits.iter().any(|h| h.sources.contains(&RecallEvidencePath::LocusGraph)),
        "precondition: the graph lane reaches its targets before the failure"
    );

    // A filler older than every browse row forces the next browse to fetch afresh,
    // so the failure is read rather than served from the recall cache.
    let mut filler = frame("filler row", "tombstone-filter");
    filler.event_time = Some(NOW - 5_000);
    coord.capture(&handle, filler, NOW).expect("capture filler");

    armed.arm(Fault::Nth(2));
    let failed = coord.recall_scored(&handle, browse_request(100, 64), NOW + 100);
    let seen = armed.seen();
    armed.disarm();
    let failed = failed.expect("the browse is Ok when the graph's tombstone read fails");

    assert!(seen >= 2, "the graph read (ordinal 2) ran: seen={seen}");
    assert!(
        failed.hits.iter().all(|h| !targets.contains(&h.id)),
        "no graph-reached drawer is served on a failed graph read: {:?}",
        failed.hits.iter().map(|h| &h.id).collect::<Vec<_>>()
    );
    assert!(
        failed.degraded_stages.iter().any(|s| s == "corpus.tombstones"),
        "the failed stage is named: {:?}",
        failed.degraded_stages
    );
}

/// Three live drawers reachable only through tunnels from one anchor. The anchor
/// is the newest row and the targets are older than a 64-row browse frontier, so
/// the graph lane is their only route into a browse. Returns the targets in filed
/// order.
fn graph_targets_behind_anchor(coord: &EstateCoordinator, handle: &EstateHandle) -> Vec<String> {
    let mut anchor_row = frame("graph anchor row", "tombstone-filter");
    anchor_row.event_time = Some(NOW + 1_000);
    let anchor = coord.capture(handle, anchor_row, NOW).expect("capture anchor").id;
    for j in 0..63 {
        let mut row = frame(&format!("newer filler {j:02}"), "tombstone-filter");
        row.event_time = Some(NOW + 500 + j);
        coord.capture(handle, row, NOW).expect("capture filler");
    }
    let mut targets: Vec<String> = Vec::new();
    for k in 0..3 {
        let mut row = frame(&format!("graph target {k:02}"), "tombstone-filter");
        row.event_time = Some(NOW - 1_000 + k as i64);
        targets.push(coord.capture(handle, row, NOW).expect("capture target").id);
    }
    let estate = coord.estate_for(handle).expect("estate");
    for (k, target) in targets.iter().enumerate() {
        estate
            .capture_tunnel(tunnel_frame(&anchor, target, "graph-link"), NOW + 10 + k as i64)
            .expect("capture tunnel");
    }
    targets
}
