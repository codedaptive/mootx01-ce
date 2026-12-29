// codechi:test zit
// Tests 1 and 2: the per-signal lane columns a Hybrid hit carries under
// `Rrf` and under `Raw`.

use genius_locus_kit::recall::{GLKRecallMode, GLKRecallScoring};

use super::four_drawer_estate;
use super::support::{by_id, expect_hybrid_columns, request, NOW};

// ---------------------------------------------------------------------------
// 1. Hybrid Rrf
// ---------------------------------------------------------------------------

/// Twin of Swift `hybridRrfHitsCarryPerSignalColumns`.
#[test]
fn hybrid_rrf_hits_carry_per_signal_columns() {
    let (coord, h, ids, query, oracle) = four_drawer_estate();
    let result = coord
        .recall_scored(&h, request(GLKRecallMode::Hybrid, GLKRecallScoring::Rrf, 10, Some(&query)), NOW + 10)
        .expect("hybrid rrf recall");
    // Under a question the locus lane supplies nothing:
    // the BM25 and vector lanes supply three drawers and the drawer no lane
    // matches is absent.
    let mut got: Vec<&str> = result.hits.iter().map(|hit| hit.id.as_str()).collect();
    got.sort_unstable();
    let mut want: Vec<&str> = vec![ids[0].as_str(), ids[1].as_str(), ids[2].as_str()];
    want.sort_unstable();
    assert_eq!(got, want, "the BM25 and vector lanes supply three drawers; the unmatched drawer is absent");
    let hits = by_id(&result.hits);
    let two = hits.get(ids[0].as_str()).expect("the two-lane drawer surfaces");
    let bm25_only = hits.get(ids[1].as_str()).expect("the BM25 drawer surfaces");
    let vector_only = hits.get(ids[2].as_str()).expect("the vector drawer surfaces");
    expect_hybrid_columns(two, &oracle, "two lanes");
    expect_hybrid_columns(bm25_only, &oracle, "BM25 only");
    expect_hybrid_columns(vector_only, &oracle, "vector only");
    // The two-lane drawer holds the reciprocal-rank sum of its two first
    // ranks and leads.
    let want_final: f32 = 1.0 / (60.0 + 1.0) + 1.0 / (60.0 + 1.0);
    assert!(
        (two.score.final_score - want_final).abs() < 1e-6,
        "two lanes: final is the RRF sum {want_final}, got {}",
        two.score.final_score
    );
    assert_eq!(result.hits[0].id, ids[0], "the two-lane drawer leads under RRF");
    assert_ne!(bm25_only.score.bm25, bm25_only.score.final_score, "BM25-only: the column is not the fused final");
    assert_ne!(vector_only.score.vector, vector_only.score.final_score, "vector-only: the column is not the fused final");
}

// ---------------------------------------------------------------------------
// 2. Hybrid Raw
// ---------------------------------------------------------------------------

/// Twin of Swift `hybridRawHitsCarryPerSignalColumns`.
/// Under a question the merge is BM25 then vector (the locus list is
/// empty): the two BM25 drawers in BM25 order, then the vector-only drawer,
/// each with its entering lane's score as final.
#[test]
fn hybrid_raw_hits_carry_per_signal_columns() {
    let (coord, h, ids, query, oracle) = four_drawer_estate();
    let result = coord
        .recall_scored(&h, request(GLKRecallMode::Hybrid, GLKRecallScoring::Raw, 10, Some(&query)), NOW + 10)
        .expect("hybrid raw recall");
    let got: Vec<&str> = result.hits.iter().map(|hit| hit.id.as_str()).collect();
    let want: Vec<&str> = vec![ids[0].as_str(), ids[1].as_str(), ids[2].as_str()];
    assert_eq!(got, want, "Raw is the BM25 list then the vector list");
    for hit in &result.hits {
        expect_hybrid_columns(hit, &oracle, &format!("raw {}", hit.id));
        let entering = oracle.bm25.get(&hit.id).or_else(|| oracle.vector.get(&hit.id)).copied().unwrap_or(0.0);
        assert!(
            (hit.score.final_score - entering).abs() < 1e-6,
            "raw {}: final is the entering lane's score {entering}, got {}",
            hit.id,
            hit.score.final_score
        );
    }
}
