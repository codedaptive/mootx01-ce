// codechi:test rit
use corpus_kit::encoder::CrossEncoderEffort;
use genius_locus_kit::recall_settings::RecallSettings;

use super::support::{open_estate, request, FRONTIER_K, NOW};

#[test]
// slow: FRONTIER_K = 80 requires more than 80 kept vectors plus nearer excluded vectors to prove the cut fills at both Low and High.
fn a_frame_excluded_row_holds_no_hamming_rank_and_no_place_in_the_cut() {
    let mut fx = open_estate("fetch-hamming-excluded", 0);
    // The kept vector rows nearest first: the admissible Hamming order.
    let mut kept: Vec<(&String, &usize)> = fx.distances.iter().filter(|(id, _)| fx.rooms[*id] == "kept").collect();
    kept.sort_by_key(|(_, d)| **d);
    let expected: Vec<String> = kept.iter().take(FRONTIER_K).map(|(id, _)| (*id).clone()).collect();
    for effort in [CrossEncoderEffort::Low, CrossEncoderEffort::High] {
        fx.coord.set_recall_settings(RecallSettings { effort: Some(effort), candidate_pick: None });
        let (_, f) = fx.coord.plan_and_fetch_union_best(&fx.handle, &request(None), NOW + 1000).expect("fetch");
        let cut: Vec<String> = f.vector_list.iter().map(|(id, _)| id.clone()).collect();
        assert!(cut.iter().all(|id| fx.rooms[id] == "kept"), "{effort:?}: an excluded row holds a Hamming rank");
        assert_eq!(cut, expected, "{effort:?}: the Hamming cut is the admissible rows' nearest {FRONTIER_K}");
        let result = fx.coord.recall_scored(&fx.handle, request(None), NOW + 1000).expect("recall");
        assert!(result.lane_ranks.iter().all(|(id, lanes)| !lanes.contains_key("hamming") || fx.rooms[id] == "kept"),
                "{effort:?}: a reported hamming rank belongs to an admissible row");
    }
}
