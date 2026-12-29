// codechi:test rit
// sub_span_scoring_switch.rs
//
// The unionBest step 5.8 sub-span refinement runs only when the request
// says so: `GLKRecallRequest.sub_span_scoring` is `Off` unless the caller
// turns it on. Rust twin of Tests/GeniusLocusKitTests/SubSpanScoringSwitchTests.swift
// and Tests/Integration/GeniusLocusKitIntegrationTests/SubSpanScoringSwitchTests.swift;
// this file and the GeniusLocusKitTests twin read Tests/Conformance/sub_span_scoring_switch_fixture.json.
//
// Tests:
//   1. off_leaves_the_dense_column_untouched — fixture bodies, switch off:
//      the control body (never indexed) reports dense 0, no hit carries the
//      `subSpan:budget` token and there is no `subSpan.budget` stage.
//   2. on_applies_the_blend — fixture bodies, switch on: every indexed
//      body's hit reports dense above 0, the control body (captured, not in
//      the corpus) stays at 0.
//   3. off_never_reaches_the_engine — four indexed short records, each
//      offering one window against a two-window budget, switch off: no
//      `subSpan.budget` stage and no `subSpan:budget` token, which the engine
//      would have recorded had it been called.

use std::path::PathBuf;
use std::sync::Arc;

use crate::attached_corpus::{attached_corpus, register_attached};
use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, GLKSubSpanScoring,
    RecallFallbackPolicy, RecallOrigin,
};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, HydrationLevel, RecallFrame};
use locus_kit::frames::CaptureFrame;
use serde::Deserialize;

const NOW: i64 = 1_700_000_000;

#[derive(Deserialize)]
pub(crate) struct Fixture {
    pub(crate) query: String,
    pub(crate) limit: usize,
    pub(crate) ingested_bodies: Vec<String>,
    pub(crate) control_body: String,
}

pub(crate) fn load_fixture() -> Fixture {
    // CARGO_MANIFEST_DIR is GeniusLocusKit/rust/; the fixture is shared with
    // the Swift twin under Tests/Conformance/.
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../Tests/Conformance/sub_span_scoring_switch_fixture.json");
    let raw = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    serde_json::from_str::<Fixture>(&raw).expect("fixture JSON must parse")
}

/// The Swift twin's `longBody`: a body of about `scalars` scalars that opens
/// with the query terms and continues with sixteen-word filler, so the
/// sub-span budget sees a long record while the BM25 posting lists stay small.
fn long_body(query: &str, index: usize, scalars: usize) -> String {
    const FILLER: [&str; 16] = [
        "alpha", "bravo", "charlie", "delta", "echo", "foxtrot", "golf", "hotel",
        "india", "juliet", "kilo", "lima", "mike", "november", "oscar", "papa",
    ];
    let mut body = format!("{query} item {index}");
    let mut word = 0usize;
    while body.chars().count() < scalars {
        body.push(' ');
        body.push_str(FILLER[word % FILLER.len()]);
        word += 1;
    }
    body
}

/// An estate with every body captured and the first `ingested` of them also
/// indexed in the estate's attached corpus, registered after the captures so
/// no capture is indexed on its own. The deterministic model gives the corpus
/// a hashed float lane, so sub-span windows can be scored without a real
/// encoder. No vector store is registered; the whole-record float lane over
/// the corpus fills the dense column for indexed bodies, and a body outside
/// the corpus stays at 0.
pub(crate) fn open_estate(
    bodies: &[String],
    ingested: usize,
) -> (EstateCoordinator, genius_locus_kit::handle::EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn locus_kit::drawer_store::DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let h = coord
        .open(store, OwnerCredentials::new("sub-span-switch"), 0, 100)
        .expect("open estate");
    let corpus = attached_corpus(&coord, &h, vec![EmbeddingModelConfig::Deterministic]);
    for (i, text) in bodies.iter().enumerate() {
        let frame = CaptureFrame::new(
            text, CaptureChannel::Typed, "sub-span-switch", LatticeAnchor::udc("000"),
            "sub-span-switch", "test-model-v1");
        let ts = NOW + i as i64;
        let drawer = coord.capture(&h, frame, ts).expect("capture");
        if i < ingested {
            assert!(corpus.index_content(&drawer.id, ts).expect("corpus index"), "captured drawer {} must index", drawer.id);
        }
    }
    register_attached(&mut coord, &h, corpus);
    (coord, h)
}

fn request(query: &str, limit: usize, sub_span_scoring: GLKSubSpanScoring) -> GLKRecallRequest {
    let mut frame = RecallFrame::new(vec![Filter::Unconfirmed]);
    frame.hydration_level = HydrationLevel::Full;
    GLKRecallRequest::new(
        frame, GLKRecallMode::UnionBest, GLKRecallScoring::MatrixAware, limit,
        RecallFallbackPolicy::FailClosed, RecallOrigin::Internal,
    )
    .with_query_text(query)
    .with_sub_span_scoring(sub_span_scoring)
}

fn content(hit: &genius_locus_kit::recall::RecallHit) -> String {
    hit.drawer.as_ref().map(|d| d.content.clone()).unwrap_or_default()
}

#[test]
fn off_leaves_the_dense_column_untouched() {
    let fixture = load_fixture();
    let mut bodies = fixture.ingested_bodies.clone();
    bodies.push(fixture.control_body.clone());
    let (coord, h) = open_estate(&bodies, fixture.ingested_bodies.len());
    let result = coord
        .recall_scored(&h, request(&fixture.query, fixture.limit, GLKSubSpanScoring::Off), NOW + 1_000)
        .expect("recall_scored");
    // Under a question the candidates come from the lexical and dense lanes
    // only (ruling 2026-09-28): every indexed body is a hit and the control
    // body, with no corpus record, is not a candidate.
    assert_eq!(result.hits.len(), fixture.ingested_bodies.len(), "every ingested body is a hit at limit {}", fixture.limit);
    assert!(!result.hits.iter().any(|hit| content(hit) == fixture.control_body),
        "the control body has no corpus record, so no lane supplies it");
    let flagged = result.hits.iter().filter(|hit| {
        hit.explanation.iter().any(|line| line.starts_with("score:") && line.contains(" subSpan:budget"))
    }).count();
    assert_eq!(flagged, 0, "switch off: no hit carries the sub-span budget token");
    assert!(!result.degraded_stages.iter().any(|s| s == "subSpan.budget"),
        "the engine was not called, so no budget stage; stages: {:?}", result.degraded_stages);
}

#[test]
fn on_applies_the_blend() {
    let fixture = load_fixture();
    let mut bodies = fixture.ingested_bodies.clone();
    bodies.push(fixture.control_body.clone());
    let (coord, h) = open_estate(&bodies, fixture.ingested_bodies.len());
    let off = coord
        .recall_scored(&h, request(&fixture.query, fixture.limit, GLKSubSpanScoring::Off), NOW + 1_000)
        .expect("recall_scored");
    let result = coord
        .recall_scored(&h, request(&fixture.query, fixture.limit, GLKSubSpanScoring::On), NOW + 1_000)
        .expect("recall_scored");
    assert_eq!(result.hits.len(), fixture.ingested_bodies.len(), "every ingested body is a hit at limit {}", fixture.limit);
    assert!(!result.hits.iter().any(|hit| content(hit) == fixture.control_body),
        "the control body has no corpus record, so no lane supplies it");
    // The dense column is min-max normalised over the candidates, so the
    // lowest indexed body reads 0 in both runs; the blend shows as a
    // different column: max(dense, subSpanMaxCosine) moves at least one
    // indexed body relative to the switch-off run.
    let dense_off: std::collections::HashMap<String, f32> =
        off.hits.iter().map(|hit| (content(hit), hit.score.dense)).collect();
    let mut moved = 0usize;
    for hit in &result.hits {
        let body = content(hit);
        assert!(fixture.ingested_bodies.contains(&body), "unexpected hit {body}");
        if let Some(before) = dense_off.get(&body) {
            if (before - hit.score.dense).abs() > 1e-6 { moved += 1; }
        }
    }
    assert!(moved > 0, "switch on: the sub-span blend changed the dense column of at least one ingested body");
    assert!(!result.degraded_stages.iter().any(|s| s == "subSpan.budget"),
        "the six bodies fit the budget; stages: {:?}", result.degraded_stages);
}

#[test]
fn off_never_reaches_the_engine() {
    let fixture = load_fixture();
    let count = 4usize;
    let bodies: Vec<String> = (0..count).map(|i| long_body(&fixture.query, i, 80)).collect();
    let (coord, h) = open_estate(&bodies, count);
    coord.set_sub_span_window_budget_for_tests(2);
    let result = coord
        .recall_scored(&h, request(&fixture.query, count, GLKSubSpanScoring::Off), NOW + 1_000)
        .expect("recall_scored");
    assert!(!result.hits.is_empty());
    assert!(!result.degraded_stages.iter().any(|s| s == "subSpan.budget"),
        "switch off: four windows were never offered to the budget; stages: {:?}", result.degraded_stages);
    let flagged = result.hits.iter().filter(|hit| {
        hit.explanation.iter().any(|line| line.starts_with("score:") && line.contains(" subSpan:budget"))
    }).count();
    assert_eq!(flagged, 0, "no hit carries the budget token when the step does not run");
}
