// codechi:test zit
// GROUP B (B-1 to B-6): coordinator.recall_scored in locusOnly mode, the
// stale-handle guard and the frontier_k formula.

use genius_locus_kit::coordinator::VerbDispatchError;
use genius_locus_kit::recall::{GLKRecallMode, GLKRecallScoring, RecallEvidencePath};

use super::support::{cap_frame, open_one, unconfirmed_request, NOW};

// ---------------------------------------------------------------------------
// GROUP B — coordinator.recall_scored behaviour
// ---------------------------------------------------------------------------

// B-1: locusOnly mode returns one hit per captured row with LocusBitmap source.
#[test]
fn b1_locus_only_returns_correct_hit_count_and_source() {
    let (coord, h) = open_one();
    coord.capture(&h, cap_frame("alpha chemistry", "study"), NOW).expect("capture a");
    coord.capture(&h, cap_frame("beta physics", "study"), NOW + 1).expect("capture b");

    let req = unconfirmed_request(GLKRecallMode::LocusOnly, GLKRecallScoring::Raw, 10);

    let result = coord.recall_scored(&h, req, NOW + 2).expect("recall_scored");
    assert_eq!(result.hits.len(), 2, "should return 2 hits");
    for hit in &result.hits {
        assert!(
            hit.sources.contains(&RecallEvidencePath::LocusBitmap),
            "locusOnly hits must have LocusBitmap source"
        );
    }
}

// B-2: locusOnly scoring: locus=1.0, final=1.0 for every hit (sentinel scores).
#[test]
fn b2_locus_only_raw_scoring_sentinel_locus_score() {
    let (coord, h) = open_one();
    coord.capture(&h, cap_frame("content", "room"), NOW).expect("capture");

    let req = unconfirmed_request(GLKRecallMode::LocusOnly, GLKRecallScoring::Raw, 5);

    let result = coord.recall_scored(&h, req, NOW + 1).expect("recall_scored");
    assert_eq!(result.hits.len(), 1);
    let sv = result.hits[0].score;
    assert!((sv.locus       - 1.0).abs() < 1e-6, "locus sentinel should be 1.0");
    assert!((sv.final_score - 1.0).abs() < 1e-6, "final_score sentinel should be 1.0");
    assert!((sv.bm25).abs() < 1e-6, "bm25 should be 0.0 for locusOnly");
    assert!((sv.vector).abs() < 1e-6, "vector should be 0.0 for locusOnly");
}

// B-3: locusOnly with limit < available rows returns exactly limit hits.
#[test]
fn b3_locus_only_respects_limit() {
    let (coord, h) = open_one();
    for i in 0..8 {
        coord
            .capture(&h, cap_frame(&format!("row {i}"), "study"), NOW + i)
            .expect("capture");
    }

    let req = unconfirmed_request(GLKRecallMode::LocusOnly, GLKRecallScoring::Raw, 3);

    let result = coord.recall_scored(&h, req, NOW + 100).expect("recall_scored");
    assert_eq!(result.hits.len(), 3, "limit=3 should return exactly 3 hits");
}

// B-4: locusOnly mode on empty estate returns empty hits.
#[test]
fn b4_locus_only_on_empty_estate_returns_empty_hits() {
    let (coord, h) = open_one();

    let req = unconfirmed_request(GLKRecallMode::LocusOnly, GLKRecallScoring::Raw, 10);

    let result = coord.recall_scored(&h, req, NOW).expect("recall_scored");
    assert!(result.hits.is_empty(), "empty estate should return no hits");
    assert!(result.union_profile.is_none());
}

// B-5: stale handle raises EstateNotOpen before plan computation, matching
// the Swift GeniusLocusKitError.estateNotOpen guard on coordinator entry.
#[test]
fn b5_stale_handle_raises_estate_not_open() {
    let (mut coord, h) = open_one();
    coord.close(&h).expect("close");

    let req = unconfirmed_request(GLKRecallMode::LocusOnly, GLKRecallScoring::Raw, 10);

    let err = coord.recall_scored(&h, req, NOW).unwrap_err();
    assert_eq!(
        err,
        VerbDispatchError::EstateNotOpen { estate_uuid: h.estate_uuid },
        "stale handle should raise EstateNotOpen"
    );
}

// B-6: frontier_k formula — min(max(limit * 4, 64), 256).
// Tests three boundary conditions:
//   limit=1  → max(4, 64)=64  → min(64, 256)=64
//   limit=10 → max(40, 64)=64 → min(64, 256)=64
//   limit=20 → max(80, 64)=80 → min(80, 256)=80
//   limit=70 → max(280, 64)=280 → min(280, 256)=256
#[test]
fn b6_frontier_k_formula() {
    let (coord, h) = open_one();

    for (limit, expected_frontier_k) in [(1, 64), (10, 64), (20, 80), (70, 256)] {
        let req = unconfirmed_request(GLKRecallMode::LocusOnly, GLKRecallScoring::Raw, limit);
        let result = coord.recall_scored(&h, req, NOW).expect("recall_scored");
        assert_eq!(
            result.plan.frontier_k,
            expected_frontier_k,
            "limit={limit} should produce frontier_k={expected_frontier_k}"
        );
    }
}
