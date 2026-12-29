// codechi:test rit
use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use corpus_kit::encoder::{CrossEncoderEffort, CrossEncoderProfile, RerankDirective};
use genius_locus_kit::recall_settings::{CandidatePick, RecallSettings};

use super::support::{open_estate, request, tag_of, Fixture, HammingPairScorer, FRONTIER_K, NOW};

const COMBOS: [(CandidatePick, CrossEncoderEffort); 4] = [
    (CandidatePick::Legacy, CrossEncoderEffort::Low), (CandidatePick::Legacy, CrossEncoderEffort::High),
    (CandidatePick::Score, CrossEncoderEffort::Low), (CandidatePick::Score, CrossEncoderEffort::High),
];

/// One pick and level: the Hamming ranks, the BM25 cut, the pool rows, then
/// an applied rerank's scored set and report.
fn combo_transcript(fx: &mut Fixture, pick: CandidatePick, effort: CrossEncoderEffort) -> Vec<String> {
    fx.coord.set_recall_settings(RecallSettings { effort: Some(effort), candidate_pick: Some(pick) });
    let (plan, f) = fx.coord.plan_and_fetch_union_best(&fx.handle, &request(None), NOW + 1000).expect("fetch");
    assert_eq!(plan.frontier_k, FRONTIER_K);
    // The precondition that keeps the transcript id-free: no two Hamming rows
    // share a score, and no admissible row has a lexical score.
    let distinct: HashSet<u32> = f.vector_list.iter().map(|(_, s)| s.to_bits()).collect();
    assert_eq!(distinct.len(), f.vector_list.len(), "{effort:?}: two Hamming rows share a score");
    assert!(f.lexical_rank_by_id.is_empty(), "{effort:?}: the fixture's admissible rows carry no weighted query word");
    let mut lines = vec![format!("# kept-only pick={} effort={}", pick.as_str(), effort.as_str())];
    let hamming: Vec<String> = f.vector_list.iter().enumerate()
        .map(|(i, (id, _))| format!("{}:{}", tag_of(&fx.tags, id), i + 1)).collect();
    lines.push(format!("hamming {} {}", hamming.len(), hamming.join(" ")));
    let cut: Vec<String> = f.bm25_list.iter().map(|(id, _)| tag_of(&fx.tags, id)).collect();
    lines.push(format!("cut {} {}", cut.len(), cut.join(" ")));
    // The pool rows: the compute stage's rows the frame admits.
    let mut pool: Vec<String> = f.sorted_ids.iter().filter(|id| f.drawer_index.contains_key(*id))
        .map(|id| tag_of(&fx.tags, id)).collect();
    pool.sort();
    lines.push(format!("pool {} {}", pool.len(), pool.join(" ")));

    let calls = Arc::new(Mutex::new(Vec::new()));
    fx.coord.register_pair_scorer(&fx.handle, Arc::new(HammingPairScorer { profile: CrossEncoderProfile::minilm_l6(), tags: Arc::clone(&calls) }));
    let result = fx.coord.recall_scored(&fx.handle, request(Some(RerankDirective::apply(Some("fetch-hamming")))), NOW + 1000)
        .expect("recall");
    let mut scored = calls.lock().unwrap().clone();
    scored.sort();
    lines.push(format!("scored {} {}", scored.len(), scored.join(" ")));
    lines.push(format!("degraded {}", result.degraded_stages.join(",")));
    match &result.cross_encoder {
        Some(r) => lines.push(format!("report status={} pool={} head={} scored={}", r.status.raw_value(), r.pool, r.head, r.scored)),
        None => lines.push("report nil".to_string()),
    }
    lines
}

#[test]
// slow: recall_fetch_hamming_filtered_fixture.txt fixes the 200-row estate across all 4 COMBOS, with 100 kept vectors crossing FRONTIER_K = 80.
fn a_filtered_frame_with_a_live_hamming_lane_gives_the_cross_port_fixture() {
    let mut fx = open_estate("fetch-hamming-filtered", 0);
    let mut lines = Vec::new();
    for (pick, effort) in COMBOS { lines.extend(combo_transcript(&mut fx, pick, effort)); }
    let text = lines.join("\n") + "\n";
    let name = "recall_fetch_hamming_filtered_fixture.txt";
    if let Some(dir) = std::env::var_os("GLK_FETCH_HAMMING_RECORD_DIR").filter(|d| !d.is_empty()) {
        std::fs::write(std::path::Path::new(&dir).join(name), &text).expect("record");
        return;
    }
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../Tests/Conformance").join(name);
    let recorded = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    assert!(text == recorded, "transcript differs from {}", path.display());
}
