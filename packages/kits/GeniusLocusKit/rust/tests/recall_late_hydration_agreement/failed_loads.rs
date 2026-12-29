// codechi:test rit
use genius_locus_kit::recall::{GLKRecallMode, GLKRecallScoring};
use locus_kit::drawer_id_mint::set_sequential_drawer_ids;
use locus_kit::filter::HydrationLevel;

use super::support::{labelled, needle_estate, request, NOW};

#[test]
// slow: the oldest query hit must lie beyond the shipping 64-row frontier in the 100-row cross-port needle fixture.
fn e_hybrid_index_is_the_whole_scan() {
    set_sequential_drawer_ids(true);
    let (coord, h, ids) = needle_estate(100);
    set_sequential_drawer_ids(false);
    coord.inject_pool_get_drawers_error("forced");
    let result = coord.recall_scored(&h,
        request(GLKRecallMode::Hybrid, GLKRecallScoring::Raw, HydrationLevel::Full, 1, "needle"),
        NOW + 1000).expect("recall");
    assert!(result.degraded_stages.iter().any(|s| s == "hybrid.getDrawers"), "{:?}", result.degraded_stages);
    assert_eq!(labelled(&result, &ids), [("d0".to_string(), true)],
        "the scan's row carries its drawer although the extra-id load failed");
}

#[test]
fn f_failed_corpus_only_load_keeps_candidates_without_a_drawer() {
    set_sequential_drawer_ids(true);
    // CorpusOnly needs a lexical hit and a non-hit, not a locus frontier cut.
    let (coord, h, ids) = needle_estate(2);
    set_sequential_drawer_ids(false);
    coord.inject_pool_get_drawers_error("forced");
    let result = coord.recall_scored(&h,
        request(GLKRecallMode::CorpusOnly, GLKRecallScoring::Raw, HydrationLevel::Full, 1, "needle"),
        NOW + 1000).expect("recall");
    assert!(result.degraded_stages.iter().any(|s| s == "corpusOnly.getDrawers"), "{:?}", result.degraded_stages);
    assert_eq!(labelled(&result, &ids), [("d0".to_string(), false)]);
    assert!(result.hits[0].drawer.is_none());
}
