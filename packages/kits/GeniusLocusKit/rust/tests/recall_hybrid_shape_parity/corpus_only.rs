// codechi:test zit
// Test 3: the per-signal lane columns a CorpusOnly `Rrf` hit carries.

use genius_locus_kit::recall::{GLKRecallMode, GLKRecallScoring, RecallEvidencePath};

use super::four_drawer_estate;
use super::support::{by_id, request, NOW};

// ---------------------------------------------------------------------------
// 3. CorpusOnly Rrf
// ---------------------------------------------------------------------------

/// Twin of Swift `corpusOnlyRrfHitsCarryPerSignalColumns`.
#[test]
fn corpus_only_rrf_hits_carry_per_signal_columns() {
    let (coord, h, ids, query, oracle) = four_drawer_estate();

    let result = coord
        .recall_scored(&h, request(GLKRecallMode::CorpusOnly, GLKRecallScoring::Rrf, 10, Some(&query)), NOW + 10)
        .expect("corpusOnly rrf recall");

    let mut got: Vec<&str> = result.hits.iter().map(|hit| hit.id.as_str()).collect();
    got.sort_unstable();
    let mut want: Vec<&str> = vec![ids[0].as_str(), ids[1].as_str(), ids[2].as_str()];
    want.sort_unstable();
    assert_eq!(got, want, "the BM25 and vector lanes supply three drawers; the locus-only drawer is absent");
    let hits = by_id(&result.hits);
    for id in [&ids[0], &ids[1], &ids[2]] {
        let hit = hits.get(id.as_str()).expect("hit surfaces");
        let want_bm25 = oracle.bm25.get(id).copied().unwrap_or(0.0);
        let want_vector = oracle.vector.get(id).copied().unwrap_or(0.0);
        assert_eq!(hit.score.locus, 0.0, "{id}: CorpusOnly has no locus lane");
        assert!(
            (hit.score.bm25 - want_bm25).abs() < 1e-6,
            "{id}: bm25 is the BM25 lane score {want_bm25}, got {}",
            hit.score.bm25
        );
        assert!(
            (hit.score.vector - want_vector).abs() < 1e-6,
            "{id}: vector is the Hamming similarity {want_vector}, got {}",
            hit.score.vector
        );
        assert_eq!(
            hit.sources.contains(&RecallEvidencePath::CorpusBm25),
            want_bm25 > 0.0,
            "{id}: BM25 provenance matches the column"
        );
        assert_eq!(
            hit.sources.contains(&RecallEvidencePath::VectorHamming),
            want_vector > 0.0,
            "{id}: vector provenance matches the column"
        );
    }
    // The BM25-only and vector-only hits carry exactly one column, and it is
    // the lane score, never the reciprocal-rank final.
    let bm25_only = hits.get(ids[1].as_str()).unwrap();
    assert!(bm25_only.score.vector == 0.0 && bm25_only.score.bm25 > 0.0, "BM25-only: one column");
    assert_ne!(bm25_only.score.bm25, bm25_only.score.final_score, "BM25-only: the column is not the fused final");
    let vector_only = hits.get(ids[2].as_str()).unwrap();
    assert!(vector_only.score.bm25 == 0.0 && vector_only.score.vector > 0.0, "vector-only: one column");
    assert_ne!(vector_only.score.vector, vector_only.score.final_score, "vector-only: the column is not the fused final");
    // The two-lane drawer holds the reciprocal-rank sum of its two first ranks.
    let two = hits.get(ids[0].as_str()).unwrap();
    let want_final: f32 = 1.0 / (60.0 + 1.0) + 1.0 / (60.0 + 1.0);
    assert!(
        (two.score.final_score - want_final).abs() < 1e-6,
        "two lanes: final is the RRF sum {want_final}, got {}",
        two.score.final_score
    );
}
