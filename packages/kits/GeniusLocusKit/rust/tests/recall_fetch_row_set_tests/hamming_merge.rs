// codechi:test zit
// A row both Hamming lanes list takes one place at the higher of its scores.

use std::collections::HashSet;

use super::support::{open_estate, request, tag_of, FIXTURE_ROWS, FIXTURE_TUNNELS, NOW};

#[test]
// slow: open_estate captures row content through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn a_row_both_hamming_lanes_list_takes_one_place_at_the_higher_score() {
    let fx = open_estate("fetch-row-set-dedupe", &FIXTURE_ROWS, &FIXTURE_TUNNELS);
    let (_, f) = fx.coord.plan_and_fetch_union_best(&fx.handle, &request(None), NOW + 1000).expect("fetch");
    let ids: Vec<&String> = f.vector_list.iter().map(|(id, _)| id).collect();
    assert_eq!(ids.iter().collect::<HashSet<_>>().len(), ids.len(), "a row holds two places in the Hamming list");
    let score = |row: usize| f.vector_list.iter().find(|(id, _)| *id == fx.ids[row]).map(|(_, s)| *s);
    assert_eq!(score(5), Some((256 - 8) as f32 / 256.0), "row 5 keeps its Lane B score (distance 8)");
    assert_eq!(score(6), Some((256 - 12) as f32 / 256.0), "row 6 keeps its Lane A score (distance 12)");
    // The admissible entries nearest first: 5 (8), 6 (12), 8 (16), 7 (30), 2 (70).
    let order: Vec<String> = f.vector_list.iter().map(|(id, _)| tag_of(&fx.tags, id)).collect();
    assert_eq!(order, ["tag5zz", "tag6zz", "tag8zz", "tag7zz", "tag2zz"]);
    let result = fx.coord.recall_scored(&fx.handle, request(None), NOW + 1000).expect("recall");
    assert_eq!(result.lane_ranks.get(&fx.ids[5]).and_then(|r| r.get("hamming")).copied(), Some(1));
}
