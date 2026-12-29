// codechi:test rit
// Test 4: the Hybrid path has no graph lane.

use genius_locus_kit::recall::{GLKRecallMode, GLKRecallScoring, RecallEvidencePath};
use locus_kit::frames::TunnelCaptureFrame;

use crate::attached_corpus::register_attached;

use super::support::{capture_frame, make_corpus, open_one, request, FRONTIER_K, NOW};

// ---------------------------------------------------------------------------
// 4. Hybrid has no graph lane
// ---------------------------------------------------------------------------

/// Twin of Swift `hybridRrfDoesNotSupplyGraphOnlyCandidates`.
///
/// Sixty-five drawers, so at the default frontier of 64 the oldest drawer
/// falls outside the locus window. A tunnel from the newest drawer reaches it.
/// The corpus holds the newest drawer only, so the BM25 lane never supplies
/// the target either: only a graph lane would. Hybrid `Rrf` returns no such
/// hit and records no graph rank; UnionBest, which has the graph lane, records
/// the target at graph rank 1 (the fixture control).
#[test]
// slow: the target capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs); 65 rows also cross the 64-row frontier.
fn hybrid_rrf_does_not_supply_graph_only_candidates() {
    let (mut coord, h) = open_one("graph");
    let corpus = make_corpus(&coord, &h);
    let query = "queryword";

    // Content strings sort the same way as capture time under the stable
    // locus sort (event_time DESC, then content DESC): "zz" leads and "0"
    // trails, the Swift twin's tiebreak.
    let target = coord
        .capture(&h, capture_frame("0 tunnel target"), NOW)
        .expect("capture target");
    for i in 1..FRONTIER_K {
        coord
            .capture(&h, capture_frame(&format!("doc{i} filler")), NOW + i as i64)
            .expect("capture filler");
    }
    let newest_content = "zz newest queryword";
    let newest = coord
        .capture(&h, capture_frame(newest_content), NOW + FRONTIER_K as i64)
        .expect("capture newest");
    assert!(corpus.index_content(&newest.id, NOW).expect("index newest"), "the newest drawer must index");
    register_attached(&mut coord, &h, corpus);

    let estate = coord.estate_for(&h).expect("estate");
    let mut tunnel = TunnelCaptureFrame::new(
        "shape-room", "shape-room", "shape-room", "shape-room", "shape-graph-link", "shape-tests",
    );
    tunnel.source_drawer_id = Some(newest.id.clone());
    tunnel.target_drawer_id = Some(target.id.clone());
    estate
        .capture_tunnel(tunnel, NOW + FRONTIER_K as i64 + 1)
        .expect("capture tunnel");

    let hybrid = coord
        .recall_scored(
            &h,
            request(GLKRecallMode::Hybrid, GLKRecallScoring::Rrf, 10, Some(query)),
            NOW + FRONTIER_K as i64 + 2,
        )
        .expect("hybrid rrf recall");
    assert!(!hybrid.hits.is_empty(), "the Hybrid recall returns the BM25 candidate");
    assert_eq!(hybrid.hits[0].id, newest.id, "the newest drawer leads: BM25 rank 1");
    assert!(
        !hybrid.hits.iter().any(|hit| hit.id == target.id),
        "Hybrid has no graph lane, so the tunnel target outside the locus frontier is absent"
    );
    assert!(
        !hybrid.lane_ranks.contains_key(&target.id),
        "no Hybrid lane ranked the target (got {:?})",
        hybrid.lane_ranks.get(&target.id)
    );
    assert!(
        !hybrid.hits.iter().any(|hit| hit.sources.contains(&RecallEvidencePath::LocusGraph)),
        "no Hybrid hit carries LocusGraph"
    );
    let newest_ranks = hybrid.lane_ranks.get(&newest.id).expect("the newest drawer is ranked");
    assert!(newest_ranks.get("locus").is_none(), "the locus lane ranks nothing under a question (got {newest_ranks:?})");
    assert_eq!(newest_ranks.get("bm25"), Some(&1), "the newest drawer is BM25 rank 1 (got {newest_ranks:?})");
    assert!(newest_ranks.get("graph").is_none(), "Hybrid records no graph rank (got {newest_ranks:?})");

    // Control: the UnionBest graph lane reaches the target through the tunnel,
    // so the fixture really does put it one tunnel away.
    let union = coord
        .recall_scored(
            &h,
            request(GLKRecallMode::UnionBest, GLKRecallScoring::Rrf, 10, Some(query)),
            NOW + FRONTIER_K as i64 + 3,
        )
        .expect("unionBest rrf recall");
    let target_ranks = union.lane_ranks.get(&target.id).expect("UnionBest ranks the target through the graph lane");
    assert_eq!(target_ranks.get("graph"), Some(&1), "UnionBest records the target at graph rank 1 (got {target_ranks:?})");
    assert!(target_ranks.get("locus").is_none(), "the target sits outside the 64-wide locus frontier");
}
