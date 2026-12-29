// codechi:test rit
//! Typed v2 transcript recall only.  The default in-memory estate has no
//! activated strict model, so it proves the required-rerank refusal without
//! loading a native model.  One test registers deterministic test encoders and
//! a pair scorer so the strict rerank applies, and proves each row carries its
//! room.

use std::sync::Arc;

use corpus_kit::encoder::{CrossEncoderProfile, EncoderError, EncoderModelSpec, PairScorer, SpanEncoder};
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::span_rerank::{encoder_spec_from_row, SpanEncoderQuerySeam, SynapseSpanVectorReader};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use synapsekit::vector_store::{SpanVectorInput, VectorStore};
use aria_mcp::{
    dispatcher::Dispatcher,
    estate_registry::EstateRegistry,
    v2::{
        operation::V2OperationEffect,
        render::V2ResultMeta,
        transcript_recall::{project_success, V2TranscriptRecallRequest},
    },
};
use serving_lib::{JSONRPCRequest, JsonValue};
use cognition_kit::PreciseMatch;
use genius_locus_kit::cross_encoder_stage::StrictTranscriptEvidence;
use serde_json::json;
use uuid::Uuid;

fn dispatcher() -> Dispatcher {
    Dispatcher::new(EstateRegistry::new_inmemory(), "ARIA", "test", "test-build", None)
}

#[test]
fn request_validation_preserves_original_classifier_query() {
    let query = "  decision with caller spacing\n";
    let request = V2TranscriptRecallRequest::decode(&JsonValue::Object(
        [("query".to_owned(), JsonValue::String(query.to_owned()))]
            .into_iter()
            .collect(),
    )).unwrap();
    assert_eq!(request.query, query);
}

fn call(dispatcher: &Dispatcher, tool: &str, arguments: serde_json::Value) -> serde_json::Value {
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({
        "jsonrpc":"2.0",
        "id":1,
        "method":"tools/call",
        "params":{"name":tool,"arguments":arguments},
    })).unwrap())
    .expect("valid JSON-RPC request");
    serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&request).encoded())
        .expect("serializable response")
}

#[test]
fn transcript_decoder_is_strict_and_catalog_advertises_only_the_callable_handler() {
    let dispatcher = dispatcher();
    let tools_request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({
        "jsonrpc":"2.0", "id":1, "method":"tools/list",
    })).unwrap())
    .expect("valid tools/list request");
    let tools = serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&tools_request).encoded()).expect("serializable response");
    assert!(tools["result"]["tools"].as_array().unwrap().iter().any(|tool| tool["name"] == "moot_memory_recall_transcript"));
    let error = call(&dispatcher, "moot_memory_recall_transcript", json!({"query":"x","legacy":true}));
    assert_eq!(error["error"]["code"], -32602, "unknown argument must be rejected by typed v2 decoder");
}

#[test]
fn unavailable_required_rerank_is_never_projected_as_generic_success() {
    let response = call(&dispatcher(), "moot_memory_recall_transcript", json!({"query":"meeting decision"}));
    assert_eq!(response["result"]["isError"], true);
    assert_eq!(response["result"]["structuredContent"]["tool"], "moot_memory_recall_transcript");
    assert_eq!(response["result"]["structuredContent"]["error"]["code"], "rerank_unavailable");
}

#[test]
fn typed_projection_preserves_drawer_uuid_fetch_reference_and_strict_evidence() {
    let memory_id = Uuid::parse_str("11111111-1111-4111-8111-111111111111").unwrap();
    let response = project_success(
        vec![PreciseMatch {
            id: memory_id.to_string(),
            room: "ignored-at-v2-boundary".to_owned(),
            content: "transcript content".to_owned(),
            score: 0.75,
            event_time: Some(1_700_000_000_000),
            span_hit: None,
        }],
        StrictTranscriptEvidence {
            available: true,
            reason: None,
            active_model_id: Some("arctic-embed-s-w60".to_owned()),
            active_model_version: Some("e596f507467533e48a2e17c007f0e1dacc837b33".to_owned()),
            query_dimension: Some(384),
            fresh_head_candidates: 1,
            scored_head_candidates: 1,
            classifier_profile_id: Some("ms-marco-minilm-l6-cross-v1".to_owned()),
            classifier_model_revision: Some("233902d25c440f23af6f7d6e94d2946bac0bee0a".to_owned()),
            validated_pool_limit: Some(50),
            validated_head_limit: Some(30),
            validated_spans_limit: Some(3),
            validated_rrf_k: Some(60),
            serving_generation: Some(7),
            freshness_verified: true,
        },
        &V2ResultMeta::incomplete("test-build", "", V2OperationEffect::Read),
    )
    .expect("typed projection");
    assert_eq!(response["isError"], false);
    assert_eq!(response["structuredContent"]["data"]["matches"][0]["memory_id"], memory_id.to_string());
    assert_eq!(response["structuredContent"]["data"]["matches"][0]["excerpt"], "transcript content");
    assert_eq!(response["structuredContent"]["data"]["matches"][0]["fetch"]["tool"], "moot_memory_get");
    assert_eq!(response["structuredContent"]["data"]["matches"][0]["fetch"]["arguments"]["memory_id"], memory_id.to_string());
    assert_eq!(response["structuredContent"]["data"]["strict_rerank"]["status"], "applied");
    assert_eq!(response["structuredContent"]["data"]["strict_rerank"]["policy_version"], "transcript_strict_v1");
    assert_eq!(response["structuredContent"]["data"]["strict_rerank"]["fresh_head_candidates"], 1);
    assert_eq!(response["structuredContent"]["data"]["strict_rerank"]["encoder_model_id"], "arctic-embed-s-w60");
    assert_eq!(response["structuredContent"]["data"]["strict_rerank"]["encoder_model_version"], "e596f507467533e48a2e17c007f0e1dacc837b33");
    assert_eq!(response["structuredContent"]["data"]["strict_rerank"]["classifier_profile"], "ms-marco-minilm-l6-cross-v1");
    assert_eq!(response["structuredContent"]["data"]["strict_rerank"]["classifier_model_revision"], "233902d25c440f23af6f7d6e94d2946bac0bee0a");
    assert_eq!(response["structuredContent"]["data"]["strict_rerank"]["pool"], 50);
    assert_eq!(response["structuredContent"]["data"]["strict_rerank"]["head"], 30);
    assert_eq!(response["structuredContent"]["data"]["strict_rerank"]["spans"], 3);
    assert_eq!(response["structuredContent"]["data"]["strict_rerank"]["rrf_k"], 60);
    assert_eq!(response["structuredContent"]["data"]["strict_rerank"]["serving_generation"], 7);
    assert_eq!(response["structuredContent"]["data"]["strict_rerank"]["freshness_verified"], true);
}

/// Encodes every query and span to the same unit vector.
struct UniformSpanEncoder(EncoderModelSpec);
impl SpanEncoder for UniformSpanEncoder {
    fn spec(&self) -> &EncoderModelSpec { &self.0 }
    fn encode_query(&self, _: &str) -> Result<Vec<f32>, EncoderError> { Ok(vec![1.0 / 384_f32.sqrt(); 384]) }
    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        Ok(spans.iter().map(|_| vec![1.0 / 384_f32.sqrt(); 384]).collect())
    }
}

/// Scores every span 1.0.
struct UniformPairScorer(CrossEncoderProfile);
impl PairScorer for UniformPairScorer {
    fn profile(&self) -> &CrossEncoderProfile { &self.0 }
    fn backend(&self) -> &str { "room-names-test" }
    fn score(&self, _: &str, spans: &[&str]) -> Result<Vec<f32>, EncoderError> { Ok(vec![1.0; spans.len()]) }
}

// BUG K-157: no Swift twin. Swift has no dispatch-level moot_memory_recall_transcript test; AriaV2TranscriptRecallTests
// drives a FakeTranscriptBackend whose rows carry a fixed room. Swift names transcript rows' rooms in CognitionKit
// (TranscriptRecall.swift, RoomNameResolution.swift), not in AriaMcpKit; Rust names them here (v2/room_names/fill_match_rooms.rs,
// called from v2/transcript_recall/execute.rs).
// A drawer filed into wing "W", room "Kitchen", with the strict rerank applied, must come back with room "Kitchen",
// not the recipe's "".
#[test]
fn transcript_recall_row_carries_the_filed_drawers_room_name_under_strict_rerank() {
    const NOW: i64 = 1_780_000_000_000;
    let registry = EstateRegistry::new_inmemory();
    let handle = registry.default.handle.clone();
    let content = "User: the kettle was descaled on sunday morning\nAssistant: noted the kettle descaling for the kitchen log";
    let drawer_id = {
        let mut coordinator = registry.coord.lock().expect("coordinator");
        let mut frame = CaptureFrame::new(content, CaptureChannel::Typed, "Kitchen",
            LatticeAnchor::udc("0"), "transcript-room-tests", "test-v1");
        frame.wing = Some("W".to_string());
        let drawer = coordinator.capture(&handle, frame, NOW).expect("file the drawer into room Kitchen");
        let corpus = crate::attached_corpus_support::attached_corpus(&coordinator, &handle,
            Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())),
            vec![corpus_kit::EmbeddingModelConfig::Deterministic]);
        corpus.index_content(&drawer.id, NOW).expect("index the drawer");
        coordinator.register_corpus(&handle, corpus).expect("register_corpus for the transcript-recall Kitchen corpus");
        let vectors = Arc::new(VectorStore::open(Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()))).expect("vector store"));
        let record = EstateCoordinator::default_encoder_model_row(true);
        let encoder: Arc<dyn SpanEncoder> = Arc::new(UniformSpanEncoder(encoder_spec_from_row(&record)));
        coordinator.seed_default_encoder_model_if_absent(&handle).expect("seed encoder model");
        coordinator.register_span_encoder(&handle, encoder.clone());
        coordinator.register_span_rerank(&handle, Arc::new(SpanEncoderQuerySeam(encoder)),
            Arc::new(SynapseSpanVectorReader(vectors.clone())), 30);
        coordinator.register_pair_scorer(&handle, Arc::new(UniformPairScorer(CrossEncoderProfile::minilm_l6())));
        vectors.write_span_vectors(&drawer.id, &record.model_id, &record.model_version,
            &(0..3).map(|index| SpanVectorInput { index, int8: vec![1; 384], scale: 0.01,
                start_word: index as usize * 4, end_word: (index as usize + 1) * 4,
                content_version: genius_locus_kit::span_content_version::span_content_version(content),
            }).collect::<Vec<_>>(), NOW).expect("write span vectors");
        drawer.id
    };
    let dispatcher = Dispatcher::new(registry, "ARIA", "test", "test-build", None);

    let response = call(&dispatcher, "moot_memory_recall_transcript", json!({"query":"kettle descaled"}));

    assert_eq!(response["result"]["isError"], false, "{response}");
    assert_eq!(response["result"]["structuredContent"]["data"]["strict_rerank"]["status"], "applied", "{response}");
    let matches = response["result"]["structuredContent"]["data"]["matches"]
        .as_array().expect("matches array");
    assert_eq!(matches.len(), 1, "fixture: the transcript recipe must return the filed drawer: {response}");
    assert_eq!(matches[0]["memory_id"], drawer_id.to_lowercase(), "{response}");
    assert_eq!(matches[0]["room"], "Kitchen", "the row must carry its drawer's room display name: {response}");
}
