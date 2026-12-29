// codechi:test rit
use corpus_kit::encoder::CrossEncoderEffort;
use genius_locus_kit::recall_settings::{bm25_list_cap, RecallSettings};

use super::support::{open_estate, request, NOW};

#[test]
fn the_bm25_list_cap_per_level_never_below_frontier_k() {
    let caps: Vec<usize> = CrossEncoderEffort::ALL.iter().map(|l| bm25_list_cap(*l, 64)).collect();
    assert_eq!(caps, [64, 128, 256, 512]);
    assert_eq!(bm25_list_cap(CrossEncoderEffort::Low, 80), 80);
    assert_eq!(bm25_list_cap(CrossEncoderEffort::Medium, 256), 256);
    assert_eq!(bm25_list_cap(CrossEncoderEffort::Ultra, 256), 512);
}

#[test]
// slow: 200 lexical matches cross bm25_list_cap's low/medium cuts (80/128 here) and pin high/ultra at all 200 rows.
fn the_bm25_list_keeps_the_levels_cap_of_the_lexical_read() {
    let (mut coord, h) = open_estate(200);
    // The limit-20 request plans frontier_k = 80, so low keeps 80 (its
    // frontier_k), medium 128, and high and ultra every one of the 200 rows.
    for (level, kept) in [(CrossEncoderEffort::Low, 80), (CrossEncoderEffort::Medium, 128),
                          (CrossEncoderEffort::High, 200), (CrossEncoderEffort::Ultra, 200)] {
        coord.set_recall_settings(RecallSettings { effort: Some(level), candidate_pick: None });
        let (plan, f) = coord.plan_and_fetch_union_best(&h, &request(None), NOW + 1000).unwrap();
        assert_eq!(plan.frontier_k, 80);
        assert_eq!(f.bm25_list.len(), kept, "{level:?}");
        assert_eq!(plan.fetch_key.bm25_list_cap, bm25_list_cap(level, plan.frontier_k));
    }
}
