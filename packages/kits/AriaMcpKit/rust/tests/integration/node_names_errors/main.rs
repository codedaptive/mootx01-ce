extern crate sqlcipher;

#[path = "../../estate_map_cluster_a_support.rs"]
mod estate_map_cluster_a_support;
#[path = "../../attached_corpus_support.rs"]
mod attached_corpus_support;
#[path = "../../first_party_provider_tests/support.rs"]
#[allow(dead_code)]
mod first_party_provider_support;
mod move_memory;

use std::{collections::BTreeMap, sync::Arc};
use aria_mcp::{dispatch::wall_now, estate_registry::{EstateRegistry, OpenEstate}, memory_adapter::dispatch_memory};
use serving_lib::JsonValue;
use aria_mcp::v2::lens_lower::{CoordinatorRecallLensLower, project_data};
use aria_mcp::v2::recall_lens::{V2RecallLensAdmission, V2RecallLensLower, V2RecallLensOperation, V2RecallLensRequest};
use locus_kit::{adjectives::AdjectiveSensitivity, filter::Filter};
use corpus_kit::encoder::{CrossEncoderProfile, EncoderError, EncoderModelSpec, PairScorer, SpanEncoder};
use genius_locus_kit::{coordinator::EstateCoordinator, span_rerank::{encoder_spec_from_row, SpanEncoderQuerySeam, SynapseSpanVectorReader}};
use persistence_kit::inmemory::InMemoryStorage;
use synapsekit::{FloatSimHashEmbeddingProvider, vector_store::{SpanVectorInput, VectorStore}};
use uuid::Uuid;
use attached_corpus_support::attached_corpus;
use estate_map_cluster_a_support::{args, SelectedV2Session};
use locus_kit::{drawer::Drawer, drawer_operational::CaptureChannel, estate_types::LatticeAnchor, filter::RecallFrame, frames::CaptureFrame};
use persistence_kit::{Column, StoragePredicate, TypedValue};

fn capture(registry: &EstateRegistry, handle: &genius_locus_kit::handle::EstateHandle, wing: &str, room: &str) -> Drawer {
    let mut frame = CaptureFrame::new("Versailles indemnity quarterly ledger", CaptureChannel::Typed, room,
        LatticeAnchor::udc("94"), "test", "test-v1");
    frame.wing = Some(wing.to_owned());
    registry.coord.lock().unwrap().capture(handle, frame, wall_now()).expect("capture")
}

fn corrupt(estate: &OpenEstate, drawer: &Drawer) {
    estate.store.storage().expect("storage").row_store().update(
        "nodes", BTreeMap::from([("created_hlc".to_owned(), TypedValue::Text("invalid".to_owned()))]),
        &StoragePredicate::Eq(Column::new("nodes", "id"), TypedValue::Text(drawer.parent_node_id.clone())),
    ).expect("corrupt node");
    let result = estate.coord.lock().unwrap().try_resolve_drawer_node_names(
        &estate.handle, &[drawer.parent_node_id.clone()]);
    assert!(result.is_err(), "precondition: corrupt node must fail resolution: {result:?}");
}

fn fixture() -> (SelectedV2Session, String) {
    let registry = EstateRegistry::new_inmemory_bare();
    let drawer = capture(&registry, &registry.default.handle, "memories", "alpha.txt");
    corrupt(&registry.default, &drawer);
    (SelectedV2Session::new(registry), drawer.id)
}

fn refusal(result: &serde_json::Value, code: &str) {
    assert_eq!(result["isError"], true, "expected {code} refusal: {result}");
    assert_eq!(result["structuredContent"]["error"]["code"], code, "{result}");
}

fn recall_refusal(result: &serde_json::Value) {
    refusal(result, "recall_unavailable");
    assert_eq!(result["structuredContent"]["error"]["message"], "The requested recall or lens operation is unavailable in the selected estate.", "{result}");
    assert_eq!(result["structuredContent"]["error"]["retryable"], false, "{result}");
}

#[test]
fn precise_recall_refuses_corrupt_room() {
    let (session, _) = fixture();
    let result = session.call("moot_recall_precise", &args!["query" => "Versailles indemnity"]).unwrap();
    recall_refusal(&result);
}

#[test]
fn temporal_recall_refuses_corrupt_room() {
    let (session, _) = fixture();
    let result = session.call("moot_recall_temporal", &args!["query" => "Versailles indemnity"]).unwrap();
    recall_refusal(&result);
}

#[test]
fn memory_get_refuses_corrupt_room() {
    let (session, id) = fixture();
    let result = session.call("moot_memory_get", &args!["memory_id" => id]).unwrap();
    refusal(&result, "estate_unavailable");
    assert_eq!(result["structuredContent"]["error"]["message"], "The memory's placement is unavailable in the selected estate.");
}

#[test]
fn estate_map_refuses_corrupt_room() {
    let (session, _) = fixture();
    let result = session.call("moot_estate_map", &args![]).unwrap();
    refusal(&result, "estate_unavailable");
    assert_eq!(result["structuredContent"]["error"]["message"], "The selected estate could not complete estate map.");
}

#[test]
fn memory_view_refuses_corrupt_room() {
    let registry = EstateRegistry::new_inmemory_bare();
    let drawer = capture(&registry, &registry.default.handle, "memories", "alpha.txt");
    corrupt(&registry.default, &drawer);
    let result = dispatch_memory(&args!["command" => "view", "path" => "/memories"],
        &registry, true, 1_790_000_000_000).unwrap();
    assert_eq!(result["isError"], true, "{result}");
    assert_eq!(result["content"][0]["text"], "Error: storage failure while reading the memories wing", "{result}");
}

#[test]
fn synthesize_refuses_corrupt_room() {
    let (session, _) = fixture();
    let result = session.call("moot_synthesize", &args![]).unwrap();
    refusal(&result, "orchestration_unavailable");
    assert_eq!(result["structuredContent"]["error"]["message"], "The selected typed orchestration operation is unavailable.");
    assert_eq!(result["structuredContent"]["error"]["retryable"], true);
}

fn comparison_registry(corrupt_default: bool) -> (EstateRegistry, String, Uuid) {
    let mut registry = EstateRegistry::new_inmemory_bare();
    let registry_id = registry.register_inmemory("peer");
    let peer = registry.coord.lock().unwrap().handles().into_iter()
        .find(|handle| *handle != registry.default.handle).expect("peer");
    let drawer = capture(&registry, &registry.default.handle, "W", "alpha");
    capture(&registry, &peer, "W", "beta");
    if corrupt_default { corrupt(&registry.default, &drawer); }
    let peer_id = uuid::Uuid::from_bytes(peer.estate_uuid).to_string();
    (registry, peer_id, registry_id)
}

fn comparison(corrupt_default: bool) -> (SelectedV2Session, String) {
    let (registry, peer_id, _) = comparison_registry(corrupt_default);
    (SelectedV2Session::new(registry), peer_id)
}

fn lens_unavailable_refusal(result: &serde_json::Value) {
    refusal(result, "lens_unavailable");
    assert_eq!(result["structuredContent"]["error"]["message"], "The requested lens operation is unavailable in the selected estate.", "{result}");
    assert_eq!(result["structuredContent"]["error"]["retryable"], false, "{result}");
    assert!(result["structuredContent"]["error"].get("recovery").is_none(), "{result}");
}

#[test]
fn divergence_of_disjoint_rooms_is_positive() {
    let (session, peer) = comparison(false);
    let result = session.call("moot_lens_divergence", &args!["comparison_estate_id" => peer]).unwrap();
    assert_eq!(result["isError"], false, "{result}");
    let value = result["structuredContent"]["data"]["divergence"]["jensenShannon"].as_f64().expect("divergence number");
    assert!(value > 0.0, "disjoint rooms must diverge: {result}");
}

#[test]
fn divergence_node_name_read_failure_is_lens_unavailable() {
    let (session, peer) = comparison(true);
    let result = session.call("moot_lens_divergence", &args!["comparison_estate_id" => peer]).unwrap();
    lens_unavailable_refusal(&result);
}

#[test]
fn divergence_recall_failure_is_lens_unavailable() {
    let (registry, peer, registry_id) = comparison_registry(false);
    let arguments = args!["comparison_estate_id" => peer];
    let registry_arguments = args!["estateID" => registry_id.to_string()];
    let handle = registry.resolve(&registry_arguments, "estateID").expect("registered peer").handle;
    assert_eq!(Uuid::from_bytes(handle.estate_uuid).to_string(), peer);
    {
        let mut coord = registry.coord.lock().unwrap();
        coord.close(&handle).expect("close peer");
        let result = coord.recall(&handle, RecallFrame::new(Vec::new()), wall_now());
        assert!(result.is_err(), "precondition: closed peer recall must fail: {result:?}");
    }
    assert_eq!(registry.resolve(&registry_arguments, "estateID").expect("peer remains registered").handle, handle);
    let session = SelectedV2Session::new(registry);
    let result = session.call("moot_lens_divergence", &arguments).unwrap();
    lens_unavailable_refusal(&result);
}

#[test]
fn overlap_recall_failure_is_lens_unavailable() {
    let (registry, peer, registry_id) = comparison_registry(false);
    let handle = registry.resolve(&args!["estateID" => registry_id.to_string()], "estateID").expect("registered peer").handle;
    registry.coord.lock().unwrap().close(&handle).expect("close peer");
    let result = SelectedV2Session::new(registry).call("moot_lens_overlap", &args!["comparison_estate_id" => peer]).unwrap();
    lens_unavailable_refusal(&result);
}

#[test]
fn overlap_reads_under_the_callers_frame() {
    let (registry, peer_id, _) = comparison_registry(false);
    let peer = registry.coord.lock().unwrap().handles().into_iter()
        .find(|handle| *handle != registry.default.handle).expect("peer");
    let restricted = capture(&registry, &registry.default.handle, "W", "restricted");
    capture(&registry, &registry.default.handle, "W", "third");
    capture(&registry, &peer, "W", "second");
    capture(&registry, &peer, "W", "third");
    registry.default.store.storage().unwrap().row_store().update("drawers", BTreeMap::from([
        ("adjectiveBitmap".to_owned(), TypedValue::Bitmap((restricted.adjective_bitmap & !(63 << 6)) | (AdjectiveSensitivity::Restricted.raw_value() << 6))),
    ]), &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(restricted.id))).unwrap();
    let mut admission = V2RecallLensAdmission {
        estate_id: registry.default.estate_id, estate_handle: registry.default.handle,
        caller_binding: "test".to_owned(), authorization_generation: "test".to_owned(),
        authorization_frame: RecallFrame::new(vec![Filter::SensitivityAtMost(AdjectiveSensitivity::Restricted)]),
        now_millis: wall_now(),
    };
    let request = V2RecallLensRequest::decode(V2RecallLensOperation::LensOverlap,
        &JsonValue::try_from(serde_json::json!({"comparison_estate_id": peer_id})).unwrap()).unwrap();
    let lower = CoordinatorRecallLensLower::new(Arc::clone(&registry.coord), vec![peer]);
    let data = project_data(&lower.execute(&admission, &request).unwrap()).unwrap();
    assert_eq!(data["bSufficient"], true, "peer must meet the anonymity floor: {data}");
    assert_eq!(data["aSufficient"], true, "caller's grant must admit the restricted drawer: {data}");
    admission.authorization_frame = RecallFrame::new(Vec::new());
    let data = project_data(&lower.execute(&admission, &request).unwrap()).unwrap();
    assert_eq!(data["bSufficient"], true, "peer must meet the anonymity floor: {data}");
    assert_eq!(data["aSufficient"], false, "default ceiling must hide the restricted drawer: {data}");
}

#[test]
fn similar_recall_refuses_corrupt_room() {
    let registry = EstateRegistry::new_inmemory();
    let drawer = capture(&registry, &registry.default.handle, "memories", "alpha.txt");
    let provider = FloatSimHashEmbeddingProvider::new("room-error-float", "1", 17, |_| Ok(vec![1.0, 0.0, 0.0, 0.0]));
    {
        let mut coordinator = registry.coord.lock().unwrap();
        let corpus = attached_corpus(&coordinator, &registry.default.handle,
            Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())),
            vec![corpus_kit::EmbeddingModelConfig::Pretrained { provider: Box::new(provider) }]);
        corpus.index_content(&drawer.id, wall_now()).expect("index");
        coordinator.register_corpus(&registry.default.handle, corpus).expect("register_corpus for the corrupt-room similar corpus");
    }
    let session = SelectedV2Session::new(registry);
    let arguments = args!["query" => "Versailles indemnity"];
    let before = session.call("moot_recall_similar", &arguments).unwrap();
    assert_eq!(before["isError"], false, "fixture must answer: {before}");
    let matches = before["structuredContent"]["data"]["matches"].as_array().unwrap();
    assert_eq!(matches.len(), 1, "fixture must return the drawer: {before}");
    assert_eq!(matches[0]["memory_id"], drawer.id.to_lowercase());
    corrupt(&session.default, &drawer);
    let result = session.call("moot_recall_similar", &arguments).unwrap();
    refusal(&result, "lane_unavailable");
    assert_eq!(result["structuredContent"]["error"]["message"], "The whole-record similarity lane is unavailable for this request.");
    assert_eq!(result["structuredContent"]["error"]["retryable"], true);
    assert_eq!(result["structuredContent"]["error"]["recovery"], serde_json::json!({"required_operation": "moot_recall_similar"}));
}

struct TestSpanEncoder(EncoderModelSpec);
impl SpanEncoder for TestSpanEncoder {
    fn spec(&self) -> &EncoderModelSpec { &self.0 }
    fn encode_query(&self, _: &str) -> Result<Vec<f32>, EncoderError> { Ok(vec![1.0 / 384_f32.sqrt(); 384]) }
    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        Ok(spans.iter().map(|_| vec![1.0 / 384_f32.sqrt(); 384]).collect())
    }
}

struct TestPairScorer(CrossEncoderProfile);
impl PairScorer for TestPairScorer {
    fn profile(&self) -> &CrossEncoderProfile { &self.0 }
    fn backend(&self) -> &str { "room-error-test" }
    fn score(&self, _: &str, spans: &[&str]) -> Result<Vec<f32>, EncoderError> { Ok(vec![1.0; spans.len()]) }
}

#[test]
fn transcript_recall_refuses_corrupt_room() {
    const NOW: i64 = 1_780_000_000_000;
    let registry = EstateRegistry::new_inmemory();
    let handle = registry.default.handle.clone();
    let content = "User: the kettle was descaled on sunday morning\nAssistant: noted the kettle descaling for the kitchen log";
    let drawer = {
        let mut coordinator = registry.coord.lock().unwrap();
        let mut frame = CaptureFrame::new(content, CaptureChannel::Typed, "Kitchen", LatticeAnchor::udc("0"), "transcript-test", "test-v1");
        frame.wing = Some("W".to_owned());
        let drawer = coordinator.capture(&handle, frame, NOW).expect("capture");
        let corpus = attached_corpus(&coordinator, &handle,
            Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())),
            vec![corpus_kit::EmbeddingModelConfig::Deterministic]);
        corpus.index_content(&drawer.id, NOW).expect("index");
        coordinator.register_corpus(&handle, corpus).expect("register_corpus for the corrupt-room transcript corpus");
        let vectors = Arc::new(VectorStore::open(Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()))).expect("vector store"));
        let record = EstateCoordinator::default_encoder_model_row(true);
        let encoder: Arc<dyn SpanEncoder> = Arc::new(TestSpanEncoder(encoder_spec_from_row(&record)));
        coordinator.seed_default_encoder_model_if_absent(&handle).expect("seed encoder");
        coordinator.register_span_encoder(&handle, encoder.clone());
        coordinator.register_span_rerank(&handle, Arc::new(SpanEncoderQuerySeam(encoder)),
            Arc::new(SynapseSpanVectorReader(vectors.clone())), 30);
        coordinator.register_pair_scorer(&handle, Arc::new(TestPairScorer(CrossEncoderProfile::minilm_l6())));
        vectors.write_span_vectors(&drawer.id, &record.model_id, &record.model_version,
            &(0..3).map(|index| SpanVectorInput { index, int8: vec![1; 384], scale: 0.01,
                start_word: index as usize * 4, end_word: (index as usize + 1) * 4,
                content_version: genius_locus_kit::span_content_version::span_content_version(content),
            }).collect::<Vec<_>>(), NOW).expect("write span vectors");
        drawer
    };
    let session = SelectedV2Session::new(registry);
    let arguments = args!["query" => "kettle descaled"];
    let before = session.call("moot_memory_recall_transcript", &arguments).unwrap();
    assert_eq!(before["isError"], false, "fixture must answer: {before}");
    assert_eq!(before["structuredContent"]["data"]["strict_rerank"]["status"], "applied", "{before}");
    let matches = before["structuredContent"]["data"]["matches"].as_array().unwrap();
    assert_eq!(matches.len(), 1, "fixture must return the drawer: {before}");
    assert_eq!(matches[0]["memory_id"], drawer.id.to_lowercase());
    corrupt(&session.default, &drawer);
    let result = session.call("moot_memory_recall_transcript", &arguments).unwrap();
    refusal(&result, "rerank_unavailable");
    assert_eq!(result["structuredContent"]["error"]["message"], "Strict transcript reranking is unavailable for this request.");
    assert_eq!(result["structuredContent"]["error"]["retryable"], true);
    assert_eq!(result["structuredContent"]["error"]["recovery"], serde_json::json!({"required_operation": "moot_memory_recall_transcript"}));
}
