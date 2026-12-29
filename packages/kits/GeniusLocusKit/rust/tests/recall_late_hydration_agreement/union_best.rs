// codechi:test rit
use genius_locus_kit::recall::{GLKRecallMode, GLKRecallScoring};
use locus_kit::drawer_id_mint::set_sequential_drawer_ids;
use locus_kit::filter::HydrationLevel;
use locus_kit::frames::TunnelCaptureFrame;

use super::support::{d, frame, labelled, labels, open, request, span_ledger, NOW};

#[test]
fn a_union_best_structured_returns_bodies() {
    set_sequential_drawer_ids(true);
    let (coord, h) = open();
    let a = coord.capture(&h, frame("locus-hit-A", "wing-A"), NOW).expect("capture A");
    let b = coord.capture(&h, frame("tunnel-neighbor-B", "wing-B"), NOW + 1).expect("capture B");
    set_sequential_drawer_ids(false);
    let mut tunnel = TunnelCaptureFrame::new("wing-A", "wing-A", "wing-B", "wing-B", "graph-lane-link", "graph-lane-tests");
    tunnel.source_drawer_id = Some(a.id.clone());
    tunnel.target_drawer_id = Some(b.id.clone());
    coord.estate_for(&h).expect("estate").capture_tunnel(tunnel, NOW + 2).expect("tunnel");
    let result = coord.recall_scored(&h,
        request(GLKRecallMode::UnionBest, GLKRecallScoring::MatrixAware, HydrationLevel::Structured, 20, "locus-hit-A"),
        NOW + 1000).expect("recall");
    assert_eq!(labelled(&result, &[a.id, b.id]), [("d1".to_string(), true), ("d0".to_string(), true)]);
    let bodies: Vec<String> = result.hits.iter().map(|h| h.drawer.as_ref().unwrap().content.clone()).collect();
    assert_eq!(bodies, ["tunnel-neighbor-B", "locus-hit-A"]);
}

#[test]
// slow: the shared recall_outputs.json shape_anti_similar/large golden input fixes all 80 rows and the uncapped-pool tie order.
fn c_union_best_tie_window_over_the_uncapped_pool() {
    set_sequential_drawer_ids(true);
    let (coord, h, ids, query) = crate::recall_shape_anti_similar_parity::large_estate();
    set_sequential_drawer_ids(false);
    let bitmap = coord.recall_scored(&h,
        request(GLKRecallMode::UnionBest, GLKRecallScoring::MatrixAware, HydrationLevel::BitmapOnly, 10, &query),
        NOW + 1000).expect("recall");
    let mut want = d(0..=6);
    want.extend(d(10..=27));
    want.extend(["d7".to_string(), "d64".to_string()]);
    assert_eq!(labels(&bitmap, &ids), want);
    assert!(labelled(&bitmap, &ids).iter().all(|(_, body)| !body));
    assert!(bitmap.degraded_stages.iter().any(|s| s == "tie.nonDeterminate"));
    let full = coord.recall_scored(&h,
        request(GLKRecallMode::UnionBest, GLKRecallScoring::MatrixAware, HydrationLevel::Full, 10, &query),
        NOW + 200_000).expect("recall");
    let want_full: Vec<String> = ["d0", "d11", "d20", "d32", "d43", "d54", "d10", "d12", "d13", "d14", "d15", "d16",
        "d17", "d21", "d22", "d23", "d24", "d25", "d26", "d27", "d30", "d31", "d33", "d34",
        "d35", "d36", "d37", "d40", "d41", "d42", "d44", "d45", "d46", "d47", "d50", "d51"]
        .iter().map(|s| s.to_string()).collect();
    assert_eq!(labels(&full, &ids), want_full);
    assert!(labelled(&full, &ids).iter().all(|(_, body)| *body));
}

#[test]
// slow: the shared 200-row span ledger is recalled through an injected pool-load failure to retain lane-only candidates.
fn d_failed_pool_load_keeps_rows_without_a_drawer() {
    set_sequential_drawer_ids(true);
    let (coord, h, ids) = span_ledger();
    set_sequential_drawer_ids(false);
    coord.inject_pool_get_drawers_error("forced");
    let result = coord.recall_scored(&h,
        request(GLKRecallMode::UnionBest, GLKRecallScoring::MatrixAware, HydrationLevel::Structured, 5, "ledger reconciled clerk"),
        NOW + 1000).expect("recall");
    assert!(result.degraded_stages.iter().any(|s| s == "pool.getDrawers"), "{:?}", result.degraded_stages);
    assert!(!result.hits.is_empty(), "the query survives on the lane signals");
    assert!(result.hits.iter().all(|hit| hit.drawer.is_none()), "no row loaded, so none carries a drawer");
    assert!(labels(&result, &ids).iter().all(|l| l != "unlabelled"));
}
