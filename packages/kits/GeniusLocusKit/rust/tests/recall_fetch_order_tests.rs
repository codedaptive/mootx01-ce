// codechi:test rit
// recall_fetch_order_tests.rs — the union-best fetch's lexical order against
// the frame (decision record
// docs/decisions/DECISION_RECALL_FETCH_ADMISSIBILITY_ORDER_2026-10-04.md).
//
// The unfiltered gate: on an unfiltered frame the fetch and the applied rerank
// equal the transcript recorded before the fetch-order change
// (Tests/Fixtures/recall_fetch_order_unfiltered_rust.txt), for both candidate
// picks at effort low and high. The fixture is never re-recorded.
//
// The filtered gate: under a frame that admits the room `kept` only, the
// lexical ranks, the BM25 cut list, the scored set and the report equal the
// cross-port fixture Tests/Conformance/recall_fetch_filtered_frame_fixture.txt
// in both ports, and no frame-excluded row holds a lexical rank or a place in
// the cut (both ports rank and cut the admissible lexical hits only).
//
// The fixture estate is built so nothing in the output depends on the drawer
// ids, which capture mints at random. The corpus quantizes every BM25 impact to
// 0.01, so equal scores are common, and the score pick breaks a tie by id. So
// the rows that can reach a rank, the cut or the pool are 47 `kept` drawers
// whose `reconciled` term frequency and length are spread so no two share a
// quantized score (each transcript asserts it). The filtered estate adds 60
// short `dropped` drawers that outscore most of them: a fetch that ranks before
// the frame fills its cut with them. 200 drawers carry no weighted query term
// (`ledger` is in every drawer and weighs nothing). The corpus's one model opts
// out of the float lane (the dense lane dark), with no vector store or span
// source, so the lexical lane is the only lane a question reads. Ids are
// written as the drawer's `tag<i>zz` token. Twin of Swift
// RecallFetchOrderTests.swift.
//
// Recording: with GLK_FETCH_ORDER_RECORD_DIR set, each test writes its
// transcript there under the fixture's file name instead of comparing.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use corpus_kit::encoder::{CrossEncoderEffort, CrossEncoderProfile, EncoderError, PairScorer, RerankDirective};
use corpus_kit::EmbeddingModelConfig;
use engram_lib::Engram;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::recall::{GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin};
use genius_locus_kit::recall_settings::{bm25_list_cap, CandidatePick, RecallSettings};
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, HydrationLevel, RecallFrame};
use locus_kit::frames::CaptureFrame;
use synapsekit::{EmbeddingProvider, SynapseKitError};

use crate::attached_corpus::{attached_corpus, register_attached};

const NOW: i64 = 1_700_000_000;
const QUERY: &str = "ledger reconciled";
/// limit 20 plans frontier_k = min(max(20 × 4, 64), 256) = 80.
const FRONTIER_K: usize = 80;
/// The kept drawers that carry `reconciled`; every one is admissible.
const KEPT_MATCHES: usize = 47;
const COMBOS: [(CandidatePick, CrossEncoderEffort); 4] = [
    (CandidatePick::Legacy, CrossEncoderEffort::Low), (CandidatePick::Legacy, CrossEncoderEffort::High),
    (CandidatePick::Score, CrossEncoderEffort::Low), (CandidatePick::Score, CrossEncoderEffort::High),
];

/// A provider with no float lane: `embed_float` returns an empty vector, which
/// the corpus reports as `UnavailableProviderOptOut` (the dense lane dark), and
/// every engram is the zero engram. The Swift twin's provider is the same.
struct FloatOptOutProvider;
impl EmbeddingProvider for FloatOptOutProvider {
    fn model_id(&self) -> &str { "fetch-order-opt-out" }
    fn model_version(&self) -> &str { "1.0.0" }
    fn embed(&self, _text: &str) -> Result<Engram, SynapseKitError> { Ok(Engram::ZERO) }
    fn embed_float(&self, _text: &str) -> Result<Vec<f32>, SynapseKitError> { Ok(Vec::new()) }
}

/// Records the drawer tag of every candidate the scorer is called for and
/// scores a span by an FNV-1a hash of its text (the Swift twin's logits).
struct FetchOrderPairScorer {
    profile: CrossEncoderProfile,
    tags: Arc<Mutex<Vec<String>>>,
}

impl PairScorer for FetchOrderPairScorer {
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

/// One fixture drawer: its `reconciled` count, `filler` count, room and
/// sensitivity.
struct Row { reconciled: usize, filler: usize, room: &'static str, sensitivity: AdjectiveSensitivity }

/// The estate's rows in capture order (tag i is row i).
/// - Kept matches j < 47: `reconciled` 1 + j / 19 times and 1 + 7 × (j mod 19)
///   fillers, so no two share a quantized BM25 score.
/// - With `with_dropped`, 60 dropped matches: `reconciled` once, no filler
///   (short, so they outscore every kept match but three).
/// - 200 kept drawers with no `reconciled` and one filler.
/// `kept_match_count` above 47 adds kept matches on the same formula (their
/// scores may tie; the content tie-break orders them without an id).
fn rows(with_dropped: bool, kept_match_count: usize) -> Vec<Row> {
    let normal = AdjectiveSensitivity::Normal;
    let mut rows: Vec<Row> = (0..kept_match_count)
        .map(|j| Row { reconciled: 1 + j / 19, filler: 1 + 7 * (j % 19), room: "kept", sensitivity: normal }).collect();
    if with_dropped {
        rows.extend((0..60).map(|_| Row { reconciled: 1, filler: 0, room: "dropped", sensitivity: normal }));
    }
    rows.extend((0..200).map(|_| Row { reconciled: 0, filler: 1, room: "kept", sensitivity: normal }));
    rows
}

/// A fresh estate of `estate_rows`; returns id → tag and id → room.
fn open_estate(owner: &str, estate_rows: &[Row])
    -> (EstateCoordinator, EstateHandle, HashMap<String, String>, HashMap<String, &'static str>) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let h = coord.open(store, OwnerCredentials::new(owner), 0, 100).expect("open");
    // The corpus needs one model; this one opts out of the float lane, so the
    // dense lane is dark and no lane but the lexical one ranks a row.
    let corpus = attached_corpus(&coord, &h, vec![EmbeddingModelConfig::Pretrained { provider: Box::new(FloatOptOutProvider) }]);
    let mut tags = HashMap::new();
    let mut rooms = HashMap::new();
    for (i, row) in estate_rows.iter().enumerate() {
        let mut words: Vec<String> = vec!["entry".into(), format!("tag{i}zz"), "ledger".into()];
        words.extend(std::iter::repeat_n("reconciled".to_string(), row.reconciled));
        words.extend(std::iter::repeat_n("filler".to_string(), row.filler));
        let content = words.join(" ");
        let mut frame = CaptureFrame::new(&content, CaptureChannel::Typed, row.room, LatticeAnchor::udc("000"),
                                          "recall-fetch-order", "test-model-v1");
        frame.sensitivity = row.sensitivity;
        let drawer = coord.capture(&h, frame, NOW + i as i64).expect("capture");
        assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer must index");
        tags.insert(drawer.id.clone(), format!("tag{i}zz"));
        rooms.insert(drawer.id, row.room);
    }
    register_attached(&mut coord, &h, corpus);
    (coord, h, tags, rooms)
}

fn request(chain: Vec<Filter>, directive: Option<RerankDirective>) -> GLKRecallRequest {
    let mut frame = RecallFrame::new(chain);
    frame.hydration_level = HydrationLevel::Full;
    let req = GLKRecallRequest::new(frame, GLKRecallMode::UnionBest, GLKRecallScoring::MatrixAware, 20,
                                    RecallFallbackPolicy::FailClosed, RecallOrigin::Internal).with_query_text(QUERY);
    match directive { Some(d) => req.with_rerank_directive(d), None => req }
}

fn bits(value: f32) -> String {
    if value.is_nan() { "nan".to_string() } else { format!("{:x}", value.to_bits()) }
}

fn tag_of(tags: &HashMap<String, String>, id: &str) -> String {
    tags.get(id).cloned().unwrap_or_else(|| "untagged".to_string())
}

/// One pick and level: the fetch's lexical ranks and BM25 cut list, then an
/// applied rerank's scored set and report. `with_hits` adds every hit with its
/// exact score bits and lane ranks (the per-port record only).
#[allow(clippy::too_many_arguments)]
fn combo_transcript(
    coord: &mut EstateCoordinator, h: &EstateHandle, tags: &HashMap<String, String>, frame_label: &str,
    chain: &[Filter], pick: CandidatePick, effort: CrossEncoderEffort, with_hits: bool,
) -> Vec<String> {
    coord.set_recall_settings(RecallSettings { effort: Some(effort), candidate_pick: Some(pick) });
    let (plan, f) = coord.plan_and_fetch_union_best(h, &request(chain.to_vec(), None), NOW + 1000).expect("fetch");
    assert_eq!(plan.frontier_k, FRONTIER_K);
    assert_eq!(plan.fetch_key.bm25_list_cap, bm25_list_cap(effort, FRONTIER_K));
    // The precondition that keeps the transcript id-free: no two ranked rows
    // share a lexical score, so the score pick never breaks a tie by id.
    let distinct: HashSet<u32> = f.lexical_score_by_id.values().map(|s| s.to_bits()).collect();
    assert_eq!(distinct.len(), f.lexical_score_by_id.len(), "{frame_label} {effort:?}: two ranked rows share a BM25 score");
    let mut lines = vec![format!("# {frame_label} pick={} effort={}", pick.as_str(), effort.as_str())];
    let mut lexical: Vec<(&String, &usize)> = f.lexical_rank_by_id.iter().collect();
    lexical.sort_by_key(|(_, rank)| **rank);
    let lexical: Vec<String> = lexical.iter().map(|(id, rank)| format!("{}:{}", tag_of(tags, id), rank)).collect();
    lines.push(format!("lexical {} {}", lexical.len(), lexical.join(" ")));
    let cut: Vec<String> = f.bm25_list.iter().map(|(id, _)| tag_of(tags, id)).collect();
    lines.push(format!("cut {} {}", cut.len(), cut.join(" ")));

    let calls = Arc::new(Mutex::new(Vec::new()));
    coord.register_pair_scorer(h, Arc::new(FetchOrderPairScorer { profile: CrossEncoderProfile::minilm_l6(), tags: Arc::clone(&calls) }));
    let result = coord.recall_scored(h, request(chain.to_vec(), Some(RerankDirective::apply(Some("fetch-order")))), NOW + 1000)
        .expect("recall");
    let mut scored = calls.lock().unwrap().clone();
    scored.sort();
    lines.push(format!("scored {} {}", scored.len(), scored.join(" ")));
    if with_hits {
        // The hits by final descending, then by tag: the result's own order
        // except inside an exact tie, which the Ranker breaks by the random id,
        // so the position of a tied hit is not id-free.
        let mut ordered: Vec<&genius_locus_kit::recall::RecallHit> = result.hits.iter().collect();
        ordered.sort_by(|a, b| b.score.final_score.partial_cmp(&a.score.final_score).unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| tag_of(tags, &a.id).cmp(&tag_of(tags, &b.id))));
        for hit in ordered {
            let mut lanes: Vec<(&String, &i64)> = result.lane_ranks.get(&hit.id).map(|m| m.iter().collect()).unwrap_or_default();
            lanes.sort();
            let lanes: Vec<String> = lanes.iter().map(|(k, v)| format!("{k}={v}")).collect();
            lines.push(format!("hit {} final={} cross={} bm25={} lanes={}", tag_of(tags, &hit.id),
                bits(hit.score.final_score), bits(hit.score.cross), bits(hit.score.bm25), lanes.join(",")));
        }
    }
    lines.push(format!("degraded {}", result.degraded_stages.join(",")));
    match &result.cross_encoder {
        Some(r) => lines.push(format!("report status={} pool={} head={} scored={}", r.status.raw_value(), r.pool, r.head, r.scored)),
        None => lines.push("report nil".to_string()),
    }
    lines
}

/// Every pick and level on one fresh estate under `chain`.
fn transcript(owner: &str, with_dropped: bool, frame_label: &str, chain: &[Filter], with_hits: bool) -> String {
    let (mut coord, h, tags, _) = open_estate(owner, &rows(with_dropped, KEPT_MATCHES));
    let mut lines = Vec::new();
    for (pick, effort) in COMBOS {
        lines.extend(combo_transcript(&mut coord, &h, &tags, frame_label, chain, pick, effort, with_hits));
    }
    lines.join("\n") + "\n"
}

/// Compare `text` with the fixture, or write it when recording.
fn check(text: &str, folder: &str, name: &str) {
    if let Some(dir) = std::env::var_os("GLK_FETCH_ORDER_RECORD_DIR").filter(|d| !d.is_empty()) {
        std::fs::write(std::path::Path::new(&dir).join(name), text).expect("record");
        return;
    }
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../Tests").join(folder).join(name);
    let recorded = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    assert!(text == recorded, "transcript differs from {}", path.display());
}

/// The frame that excludes every `dropped` drawer.
fn kept_only() -> Vec<Filter> { vec![Filter::InRoom("kept".to_string())] }

#[test]
// slow: recall_fetch_order_unfiltered_rust.txt fixes KEPT_MATCHES = 47 plus 200 nonmatches and every rank, score, hit and report across all 4 COMBOS.
fn an_unfiltered_frame_equals_the_output_recorded_before_the_change() {
    let text = transcript("fetch-order-unfiltered", false, "unfiltered", &[], true);
    check(&text, "Fixtures", "recall_fetch_order_unfiltered_rust.txt");
}

#[test]
// slow: recall_fetch_filtered_frame_fixture.txt fixes KEPT_MATCHES = 47, 60 dropped matches and 200 nonmatches across all 4 COMBOS at FRONTIER_K = 80.
fn a_filtered_frame_gives_the_cross_port_fixture() {
    let text = transcript("fetch-order-filtered", true, "kept-only", &kept_only(), false);
    check(&text, "Conformance", "recall_fetch_filtered_frame_fixture.txt");
}

/// The structural test's kept matches: more than the low cut (80), so the cut
/// drops admissible rows at low and keeps them all at high (256).
const WIDE_KEPT_MATCHES: usize = 120;

#[test]
// slow: 120 kept lexical matches cross the shipping frontier and effort-level cuts while excluded rows remain rankless.
fn a_frame_excluded_row_holds_no_lexical_rank_and_no_place_in_the_cut() {
    let (mut coord, h, _, rooms) = open_estate("fetch-order-excluded", &rows(true, WIDE_KEPT_MATCHES));
    for effort in [CrossEncoderEffort::Low, CrossEncoderEffort::High] {
        coord.set_recall_settings(RecallSettings { effort: Some(effort), candidate_pick: None });
        let cap = bm25_list_cap(effort, FRONTIER_K);
        let (_, f) = coord.plan_and_fetch_union_best(&h, &request(kept_only(), None), NOW + 1000).expect("fetch");
        assert_eq!(f.reads.frame_scans, 0, "a room frame under a question scans nothing");
        assert!(f.lexical_rank_by_id.keys().all(|id| rooms[id] == "kept"), "{effort:?}: an excluded row holds a lexical rank");
        assert!(f.lexical_score_by_id.keys().all(|id| rooms[id] == "kept"));
        assert_eq!(f.lexical_rank_by_id.len(), WIDE_KEPT_MATCHES);
        let mut ranks: Vec<usize> = f.lexical_rank_by_id.values().copied().collect();
        ranks.sort();
        assert_eq!(ranks, (1..=WIDE_KEPT_MATCHES).collect::<Vec<_>>(), "ranks are 1..=n over the admissible rows");
        let mut by_rank: Vec<(&String, &usize)> = f.lexical_rank_by_id.iter().collect();
        by_rank.sort_by_key(|(_, r)| **r);
        let first: Vec<String> = by_rank.iter().take(cap).map(|(id, _)| (*id).clone()).collect();
        let cut: Vec<String> = f.bm25_list.iter().map(|(id, _)| id.clone()).collect();
        assert_eq!(cut.len(), cap.min(WIDE_KEPT_MATCHES));
        assert_eq!(cut, first, "{effort:?}: the cut is the admissible rows' first {cap}");
    }
}

#[test]
fn a_lexical_match_the_frame_withholds_counts_in_the_withheld_count() {
    // Two lexical matches among five rows keep `reconciled` discriminative;
    // only one match is restricted, so neither the golden corpus nor its cuts are needed.
    let mut estate_rows = vec![Row { reconciled: 1, filler: 1, room: "kept", sensitivity: AdjectiveSensitivity::Normal }];
    estate_rows.extend((0..3).map(|_| Row { reconciled: 0, filler: 1, room: "kept", sensitivity: AdjectiveSensitivity::Normal }));
    estate_rows.push(Row { reconciled: 1, filler: 0, room: "kept", sensitivity: AdjectiveSensitivity::Restricted });
    let (coord, h, tags, _) = open_estate("fetch-order-withheld", &estate_rows);
    let restricted_tag = format!("tag{}zz", estate_rows.len() - 1);
    let result = coord.recall_scored(&h, request(vec![], None), NOW + 1000).expect("recall");
    assert!(!result.hits.iter().any(|hit| tag_of(&tags, &hit.id) == restricted_tag), "the restricted row never surfaces");
    assert_eq!(result.withheld_by_sensitivity, 1, "the one withheld lexical match is the question's withheld count");
}
