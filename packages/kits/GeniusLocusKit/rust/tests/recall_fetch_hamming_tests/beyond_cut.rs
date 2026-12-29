// codechi:test rit
use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use corpus_kit::encoder::{CrossEncoderEffort, CrossEncoderProfile, RerankDirective};
use genius_locus_kit::recall_settings::{bm25_list_cap, RecallSettings};

use super::support::{open_estate, request, tag_of, HammingPairScorer, FRONTIER_K, NOW};

#[test]
// slow: the 220-row admitted pool crosses both shipping lane cuts and is scored at both effort levels.
fn a_row_ranked_beyond_a_lanes_cut_is_a_pool_row_and_is_scored() {
    // 120 kept lexical matches: the low BM25 cut (80) leaves 40 admissible
    // lexical rows beyond it; the Hamming cut (80) leaves 20 kept vector rows
    // beyond it at every level. The pool is every lane's proposals before the
    // caps (GENIUSLOCUSKIT_SPEC § Pool ceiling, Bob's ruling M-R1 B), so those
    // rows stay pool rows with no lane rank. The cross-encoder pool and head
    // are raised to the ceiling (512), above the 220 admissible rows, so the
    // scored set is every admissible pool row. Spans ask for 64 (clamped to
    // the profile's) so a long row's windows still carry its tag.
    let mut fx = open_estate("fetch-hamming-beyond-cut", 120);
    fx.coord.provision_cross_encoder_limits(&fx.handle, 512, 512, 64).expect("limits");
    for effort in [CrossEncoderEffort::Low, CrossEncoderEffort::High] {
        fx.coord.set_recall_settings(RecallSettings { effort: Some(effort), candidate_pick: None });
        let cap = bm25_list_cap(effort, FRONTIER_K);
        let (_, f) = fx.coord.plan_and_fetch_union_best(&fx.handle, &request(None), NOW + 1000).expect("fetch");
        assert_eq!(f.bm25_list.len(), cap.min(120));
        assert_eq!(f.vector_list.len(), FRONTIER_K);
        let beyond_lexical: HashSet<&String> = f.lexical_rank_by_id.iter().filter(|(_, r)| **r > cap).map(|(id, _)| id).collect();
        let beyond_hamming: HashSet<&String> = fx.distances.iter()
            .filter(|(id, d)| fx.rooms[*id] == "kept" && **d > 60 + FRONTIER_K).map(|(id, _)| id).collect();
        assert_eq!(beyond_lexical.len(), 120usize.saturating_sub(cap));
        assert_eq!(beyond_hamming.len(), 100 - FRONTIER_K);
        assert!(beyond_lexical.iter().chain(beyond_hamming.iter()).all(|id| f.drawer_index.contains_key(*id)),
                "{effort:?}: a row beyond a lane's cut stays an admitted pool row");
        assert!(f.drawer_index.keys().all(|id| fx.rooms[id] == "kept"), "{effort:?}: an excluded row is admitted");
        let mut sorted = f.sorted_ids.clone();
        sorted.sort();
        assert_eq!(f.sorted_ids, sorted, "{effort:?}: the rows are sorted by id");
        assert!(f.drawer_index.keys().all(|id| f.sorted_ids.contains(id)), "{effort:?}: an admitted row is not a pool row");
        assert!(f.vector_list.iter().all(|(id, _)| !beyond_hamming.contains(id)),
                "{effort:?}: a row beyond the Hamming cut holds a place in the cut");
        let calls = Arc::new(Mutex::new(Vec::new()));
        fx.coord.register_pair_scorer(&fx.handle, Arc::new(HammingPairScorer { profile: CrossEncoderProfile::minilm_l6(), tags: Arc::clone(&calls) }));
        let result = fx.coord.recall_scored(&fx.handle, request(Some(RerankDirective::apply(Some("fetch-hamming")))), NOW + 1000)
            .expect("recall");
        assert!(result.hits.iter().all(|h| fx.rooms[&h.id] == "kept"), "{effort:?}: a hit is an admissible row");
        // The scored set is every admissible pool row.
        let mut scored = calls.lock().unwrap().clone();
        scored.sort();
        let mut expected_scored: Vec<String> = f.drawer_index.keys().map(|id| tag_of(&fx.tags, id)).collect();
        expected_scored.sort();
        expected_scored.dedup();
        assert_eq!(scored, expected_scored, "{effort:?}: the cross-encoder pool is every admissible pool row");
    }
}
