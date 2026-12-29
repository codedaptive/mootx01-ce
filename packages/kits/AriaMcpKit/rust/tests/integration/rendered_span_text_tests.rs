// codechi:test rit
//! Joins the opened estate, real Synapse span rows, GLK/Cognition recall and
//! ARIA's typed precise-recall entry. Swift reads the same literal fixture.
//! Only query inference is deterministic; no model/native runtime is loaded.

use std::{collections::{BTreeMap, HashMap}, sync::Arc};
use aria_mcp::{
    estate_registry::{EstateOpening, EstateRegistry},
    v2::recall_lens::{execute_precise_recall, V2RecallLensOperation, V2RecallLensRequest},
};
use serving_lib::JsonValue;
use genius_locus_kit::span_rerank::{SpanRerankEncoding, SpanRerankError, SynapseSpanVectorReader};
use locus_kit::{drawer_operational::CaptureChannel, estate_types::LatticeAnchor,
    filter::Filter, frames::CaptureFrame, provenance::Sensitivity};
use serde::Deserialize;
use synapsekit::vector_store::SpanVectorInput;

const NOW: i64 = 1_700_000_000_000;
const MODEL: &str = "rendered-span-fixture-v1";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Vector {
    name: String,
    content: String,
    subject: String,
    start_word: usize,
    end_word: usize,
    provenance_raw: i64,
    has_span: bool,
    stale_version: bool,
    expected_best_span: Option<String>,
}
#[derive(Deserialize)]
struct Fixture { cases: Vec<Vector> }

struct QueryEncoder;
impl SpanRerankEncoding for QueryEncoder {
    fn model_id(&self) -> &str { MODEL }
    fn encode_query(&self, _text: &str) -> Result<Vec<f32>, SpanRerankError> {
        let mut result = vec![0.0; 384];
        result[0] = 1.0;
        Ok(result)
    }
}

fn fixture() -> Fixture {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../Tests/Conformance/rendered_span_text_fixtures.json");
    let data = std::fs::read(&path).expect("read the shared rendered-span fixture");
    serde_json::from_slice(&data).expect("decode the shared rendered-span fixture")
}

fn run(vector: &Vector) {
    let registry = EstateRegistry::new_inmemory_with(EstateOpening::TRANSIENT);
    let shared = Arc::clone(&registry.coord);
    let handle = registry.default.handle;
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut coordinator = shared.lock().expect("fixture coordinator");
        let vectors = coordinator.vector_store_for(&handle).expect("real estate vector store");
        let mut frame = CaptureFrame::new(&vector.content, CaptureChannel::Typed,
            "notes", LatticeAnchor::udc("004"), "rendered-span-integration", MODEL);
        frame.subject = Some(vector.subject.clone());
        // Adjective sensitivity remains Normal, so the match reaches ARIA.
        // Provenance independently tests its withheld-body rendering gate.
        frame.provenance_sensitivity = match vector.provenance_raw {
            0 => Sensitivity::Normal,
            16 => Sensitivity::Elevated,
            32 => Sensitivity::Restricted,
            48 => Sensitivity::Secret,
            _ => panic!("fixture provenance must name an explicit tier"),
        };
        // Row-only capture does not publish lexical candidates. Use the public
        // inline intake path, and nonmatching documents make the query's IDF
        // positive without supplying a fake recall candidate.
        for index in 0..3 {
            let filler = CaptureFrame::new(format!("invoice archive receipt number {index}"),
                CaptureChannel::Typed, "notes", LatticeAnchor::udc("004"),
                "rendered-span-integration", MODEL);
            coordinator.capture_with_mode(&handle, filler, NOW,
                genius_locus_kit::intake::WriteMode::Impatient).expect("publish nonmatching lexical document");
        }
        let drawer = coordinator.capture_with_mode(&handle, frame, NOW,
            genius_locus_kit::intake::WriteMode::Impatient).expect("publish real fixture content");
        if vector.has_span {
            let version = if vector.stale_version { "0000000000000000".to_owned() }
                else { genius_locus_kit::span_content_version::span_content_version(&vector.content) };
            let mut negative = vec![0_i8; 384]; negative[0] = -127;
            let mut positive = vec![0_i8; 384]; positive[0] = 127;
            vectors.write_span_vectors(&drawer.id, MODEL, "1", &[
                SpanVectorInput { index: 0, int8: negative, scale: 1.0 / 127.0,
                    start_word: 0, end_word: 1, content_version: version.clone() },
                SpanVectorInput { index: 1, int8: positive, scale: 1.0 / 127.0,
                    start_word: vector.start_word, end_word: vector.end_word, content_version: version },
            ], NOW).expect("persist the competing source spans");
        }
        // Existing lifecycle seam; the reader is the real store, not a fake
        // returning a preselected SpanRerankHit or snippet.
        coordinator.register_span_rerank(&handle, Arc::new(QueryEncoder),
            Arc::new(SynapseSpanVectorReader(vectors)), 30);
        let matches = cognition_kit::precise_recall::run(&coordinator, &handle, "spanprobe",
            Filter::CurrentlyBelieve, 20, 100, None, NOW, &HashMap::new())
            .expect("real GLK/Cognition recall");
        let matched = matches.iter().find(|row| row.id == drawer.id)
            .expect("the captured row must reach the real recall result");
        if vector.has_span {
            let hit = matched.span_hit.as_ref().expect("genuine persisted span hit");
            assert_eq!(hit.best_span_index, 1, "{}: higher-scoring source span wins", vector.name);
            assert_eq!(hit.best_span_start, vector.start_word, "{}", vector.name);
            assert_eq!(hit.best_span_end, vector.end_word, "{}: uncapped hit reaches renderer", vector.name);
        } else {
            assert!(matched.span_hit.is_none(), "{}: no fabricated span hit", vector.name);
        }
        let arguments = JsonValue::Object(BTreeMap::from([
            ("query".to_owned(), JsonValue::String("spanprobe".to_owned())),
        ]));
        let request = V2RecallLensRequest::decode(V2RecallLensOperation::RecallPrecise, &arguments)
            .expect("valid typed precise-recall request");
        let output = execute_precise_recall(&coordinator, &handle, &request, NOW)
            .expect("ARIA public typed precise-recall entry");
        let row = output.results.iter().find(|row| row["id"].as_str() == Some(&drawer.id))
            .expect("captured row survives the public projection");
        match &vector.expected_best_span {
            Some(expected) => {
                let actual = row["bestSpan"].as_str().expect("fixture requires bestSpan");
                assert_eq!(actual.as_bytes(), expected.as_bytes(), "{}: shared byte-exact oracle", vector.name);
            }
            None => assert!(row.get("bestSpan").is_none(), "{}: withheld/deduplicated span absent", vector.name),
        }
    }));
    // A poisoned mutex here only records the caught assertion panic. Recover
    // it for checked cleanup, then resume that same panic; never swallow it.
    shared.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
        .close(&handle).expect("close the fixture estate on success or assertion failure");
    if let Err(failure) = outcome { std::panic::resume_unwind(failure); }
}

#[test]
fn selected_spans_reach_rendered_best_span() {
    let vectors = fixture().cases;
    assert_eq!(vectors.len(), 8, "both ports exercise every shared case");
    for vector in &vectors { run(vector); }
}
