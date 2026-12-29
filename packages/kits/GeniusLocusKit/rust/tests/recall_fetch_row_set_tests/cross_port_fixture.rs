// codechi:test rit
// The cross-port fixture Tests/Conformance/recall_fetch_row_set_fixture.txt:
// one transcript per candidate pick and level, plus the Jaccard Hamming list.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use corpus_kit::encoder::{CrossEncoderEffort, CrossEncoderProfile, EncoderError, PairScorer, RerankDirective};
use genius_locus_kit::recall::RecallShape;
use genius_locus_kit::recall_settings::{CandidatePick, RecallSettings};

use super::support::{graph_order, open_estate, request, tag_of, Fixture, FIXTURE_ROWS, FIXTURE_TUNNELS, NOW};

/// limit 20 plans frontier_k = min(max(20 × 4, 64), 256) = 80.
const FRONTIER_K: usize = 80;
const COMBOS: [(CandidatePick, CrossEncoderEffort); 4] = [
    (CandidatePick::Legacy, CrossEncoderEffort::Low), (CandidatePick::Legacy, CrossEncoderEffort::High),
    (CandidatePick::Score, CrossEncoderEffort::Low), (CandidatePick::Score, CrossEncoderEffort::High),
];

/// Records the drawer tag of every candidate the scorer is called for and
/// scores a span by an FNV-1a hash of its text (the Swift twin's logits).
struct RowSetPairScorer {
    profile: CrossEncoderProfile,
    tags: Arc<Mutex<Vec<String>>>,
}

impl PairScorer for RowSetPairScorer {
    fn profile(&self) -> &CrossEncoderProfile { &self.profile }
    fn backend(&self) -> &str { "fixture" }
    fn score(&self, _query: &str, spans: &[&str]) -> Result<Vec<f32>, EncoderError> {
        let tag = spans.iter().flat_map(|s| s.split(' ')).find(|w| w.starts_with("tag") && w.ends_with("zz"))
            .unwrap_or("untagged").to_string();
        self.tags.lock().unwrap().push(tag);
        Ok(spans.iter().map(|span| {
            let hash = span.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3));
            (hash % 100_000) as f32 / 1_000.0 - 50.0
        }).collect())
    }
}

/// One pick and level: the Hamming list, the graph ranks, the BM25 cut, the
/// pool rows, then an applied rerank's scored set, the hits' lane ranks and the
/// report.
fn combo_transcript(fx: &mut Fixture, pick: CandidatePick, effort: CrossEncoderEffort) -> Vec<String> {
    fx.coord.set_recall_settings(RecallSettings { effort: Some(effort), candidate_pick: Some(pick) });
    let (plan, f) = fx.coord.plan_and_fetch_union_best(&fx.handle, &request(None), NOW + 1000).expect("fetch");
    assert_eq!(plan.frontier_k, FRONTIER_K);
    let distinct: HashSet<u32> = f.vector_list.iter().map(|(_, s)| s.to_bits()).collect();
    assert_eq!(distinct.len(), f.vector_list.len(), "{effort:?}: two Hamming entries share a score");
    let mut lines = vec![format!("# row-set pick={} effort={}", pick.as_str(), effort.as_str())];
    // Each Hamming entry with its 1-based position and its distance (the
    // similarity is `1 − d/256`, so the distance is exact).
    let hamming: Vec<String> = f.vector_list.iter().enumerate()
        .map(|(i, (id, s))| format!("{}:{}:d{}", tag_of(&fx.tags, id), i + 1, (256.0 - s * 256.0).round() as i64)).collect();
    lines.push(format!("hamming {} {}", hamming.len(), hamming.join(" ")));
    let graph: Vec<String> = graph_order(&f.graph_score_map).iter().enumerate()
        .map(|(i, id)| format!("{}:{}", tag_of(&fx.tags, id), i + 1)).collect();
    lines.push(format!("graph {} {}", graph.len(), graph.join(" ")));
    let cut: Vec<String> = f.bm25_list.iter().map(|(id, _)| tag_of(&fx.tags, id)).collect();
    lines.push(format!("cut {} {}", cut.len(), cut.join(" ")));
    let mut pool: Vec<String> = f.sorted_ids.iter().filter(|id| f.drawer_index.contains_key(*id))
        .map(|id| tag_of(&fx.tags, id)).collect();
    pool.sort();
    lines.push(format!("pool {} {}", pool.len(), pool.join(" ")));

    let calls = Arc::new(Mutex::new(Vec::new()));
    fx.coord.register_pair_scorer(&fx.handle, Arc::new(RowSetPairScorer { profile: CrossEncoderProfile::minilm_l6(), tags: Arc::clone(&calls) }));
    let result = fx.coord.recall_scored(&fx.handle, request(Some(RerankDirective::apply(Some("fetch-row-set")))), NOW + 1000)
        .expect("recall");
    let mut scored = calls.lock().unwrap().clone();
    scored.sort();
    lines.push(format!("scored {} {}", scored.len(), scored.join(" ")));
    // Every hit's supply-lane ranks, hits by tag.
    let mut lanes: Vec<String> = result.hits.iter().map(|h| {
        let ranks = result.lane_ranks.get(&h.id).cloned().unwrap_or_default();
        let parts: Vec<String> = ["locus", "graph", "bm25", "hamming", "dense"].iter()
            .filter_map(|k| ranks.get(*k).map(|r| format!("{k}={r}"))).collect();
        format!("{}[{}]", tag_of(&fx.tags, &h.id), parts.join(","))
    }).collect();
    lanes.sort();
    lines.push(format!("lanes {} {}", lanes.len(), lanes.join(" ")));
    lines.push(format!("degraded {}", result.degraded_stages.join(",")));
    match &result.cross_encoder {
        Some(r) => lines.push(format!("report status={} pool={} head={} scored={}", r.status.raw_value(), r.pool, r.head, r.scored)),
        None => lines.push("report nil".to_string()),
    }
    lines
}

/// The Hamming list under a Jaccard Shape: both lanes read the Shape's binary
/// metric, Lane A scored by its exact similarity, Lane B `1 − d/256` from its
/// distance (written `d` here as `256 − 256 × score`, rounded).
fn jaccard_transcript(fx: &mut Fixture) -> Vec<String> {
    fx.coord.set_recall_settings(RecallSettings { effort: Some(CrossEncoderEffort::Low), candidate_pick: None });
    let shape = RecallShape::new(HashMap::new(), None).with_binary_metric("jaccard");
    let (_, f) = fx.coord.plan_and_fetch_union_best(&fx.handle, &request(None).with_recall_shape(shape), NOW + 1000)
        .expect("fetch");
    let hamming: Vec<String> = f.vector_list.iter().enumerate()
        .map(|(i, (id, s))| format!("{}:{}:d{}", tag_of(&fx.tags, id), i + 1, (256.0 - s * 256.0).round() as i64)).collect();
    vec!["# row-set jaccard effort=low".to_string(), format!("hamming {} {}", hamming.len(), hamming.join(" "))]
}

#[test]
fn a_live_lane_b_and_a_tunnel_to_an_excluded_row_give_the_cross_port_fixture() {
    let mut fx = open_estate("fetch-row-set-fixture", &FIXTURE_ROWS, &FIXTURE_TUNNELS);
    let mut lines = Vec::new();
    for (pick, effort) in COMBOS { lines.extend(combo_transcript(&mut fx, pick, effort)); }
    lines.extend(jaccard_transcript(&mut fx));
    let text = lines.join("\n") + "\n";
    let name = "recall_fetch_row_set_fixture.txt";
    if let Some(dir) = std::env::var_os("GLK_FETCH_ROW_SET_RECORD_DIR").filter(|d| !d.is_empty()) {
        std::fs::write(std::path::Path::new(&dir).join(name), &text).expect("record");
        return;
    }
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../Tests/Conformance").join(name);
    let recorded = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    assert!(text == recorded, "transcript differs from {}", path.display());
}
