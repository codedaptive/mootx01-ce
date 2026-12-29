//! Shared setup for the P05 suites: the shared JSON fixture, the fixed span
//! encoder, the estate environment, the encoded-drawer builder and the
//! centroid checkpoint readers. Past 150 lines because the checkpoint readers
//! serve three pieces and the fixture environment serves all of them, and both
//! are setup, so they live here rather than in a test file.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use corpus_kit::encoder::{EncoderError, EncoderModelSpec, Pooling, SpanEncoder};
use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use serde::Deserialize;
use synapsekit::{SpanVectorInput, VectorStore};
use uuid::Uuid;

/// The suite's one instant, epoch milliseconds: the Swift twin's
/// `Date(timeIntervalSince1970: 1_800_000_000)` (P05ArcticCentroidTests).
pub(super) const NOW: i64 = 1_800_000_000_000;
pub(super) const MODEL_ID: &str = "arctic-test-w60";

#[derive(Deserialize)]
struct Span { index: u32, #[serde(rename = "startWord")] start_word: usize,
    #[serde(rename = "endWord")] end_word: usize, int8: Vec<i8>, scale: f32 }
#[derive(Deserialize)]
pub(super) struct Source { pub(super) key: String, pub(super) id: String, pub(super) text: String, pub(super) sensitivity: String,
    pub(super) eligible: bool, spans: Vec<Span> }
#[derive(Deserialize)]
pub(super) struct Room { pub(super) key: String, pub(super) sources: Vec<Source> }
#[derive(Deserialize)]
pub(super) struct Rewrite { #[serde(rename = "sourceKey")] pub(super) source_key: String, pub(super) text: String }
#[derive(Deserialize)]
pub(super) struct Fixture { pub(super) query: String, #[serde(rename = "modelVersion")] pub(super) model_version: String,
    pub(super) rooms: Vec<Room>, pub(super) rewrite: Rewrite }

fn fixture() -> Fixture {
    serde_json::from_str(include_str!("../../../Tests/Fixtures/adr032033/P05-arctic-centroids.json"))
        .expect("shared P05 fixture")
}

pub(super) struct FixedEncoder { spec: EncoderModelSpec }
impl FixedEncoder {
    pub(super) fn new() -> Self {
        Self { spec: EncoderModelSpec { model_id: MODEL_ID.into(), model_version: "1.0".into(),
            dim: 2, query_prefix: String::new(), doc_prefix: String::new(), pooling: Pooling::Mean,
            tokenizer_hash: "p05-fixed".into(), window_words: 60, overlap_divisor: 2,
            max_spans: 8, max_sequence: 512 } }
    }
}
impl SpanEncoder for FixedEncoder {
    fn spec(&self) -> &EncoderModelSpec { &self.spec }
    fn encode_query(&self, _text: &str) -> Result<Vec<f32>, EncoderError> { Ok(vec![1.0, 0.0]) }
    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        Ok(spans.iter().map(|_| vec![1.0, 0.0]).collect())
    }
}

pub(super) fn source_storage() -> (EstateCoordinator, EstateHandle) {
    let mut coordinator = EstateCoordinator::new();
    let drawer_store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coordinator.open(drawer_store, OwnerCredentials::new("p05-arctic-tests"), 0, 100)
        .expect("open source estate");
    (coordinator, handle)
}

fn sensitivity(value: &str) -> AdjectiveSensitivity {
    match value { "elevated" => AdjectiveSensitivity::Elevated,
        "restricted" => AdjectiveSensitivity::Restricted, "secret" => AdjectiveSensitivity::Secret,
        _ => AdjectiveSensitivity::Normal }
}

pub(super) fn environment() -> (Fixture, EstateCoordinator, EstateHandle, Arc<VectorStore>, HashMap<String, String>, Arc<dyn Storage>) {
    environment_on(Arc::new(InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory))))
}

pub(super) fn environment_on(vector_storage: Arc<dyn Storage>) -> (Fixture, EstateCoordinator, EstateHandle, Arc<VectorStore>, HashMap<String, String>, Arc<dyn Storage>) {
    let fixture = fixture();
    let (mut coordinator, handle) = source_storage();
    let vectors = Arc::new(VectorStore::open(vector_storage.clone()).expect("open vector store"));
    let corpus = crate::attached_corpus::attached_corpus(&coordinator, &handle,
        vec![corpus_kit::EmbeddingModelConfig::Deterministic]);
    crate::attached_corpus::register_attached(&mut coordinator, &handle, corpus);
    coordinator.register_vector_store(&handle, Arc::clone(&vectors));
    coordinator.register_span_encoder(&handle, Arc::new(FixedEncoder::new()));

    let mut captured = HashMap::new();
    for room in &fixture.rooms {
        for source in &room.sources {
            let mut frame = CaptureFrame::new(&source.text, CaptureChannel::Typed, &room.key,
                LatticeAnchor::udc("000"), "p05-tests", "p05-fixed");
            frame.wing = Some("engineering".into());
            frame.sensitivity = sensitivity(&source.sensitivity);
            frame.lineage_id = Some(Uuid::parse_str(&source.id).expect("fixture lineage UUID"));
            // The stored-span and centroid lanes consume source rows, not SSC facts.
            let drawer = coordinator.estate_for(&handle).unwrap().capture(frame, NOW).expect("capture P05 source");
            let rows: Vec<_> = source.spans.iter().map(|span| SpanVectorInput {
                index: span.index, int8: span.int8.clone(), scale: span.scale,
                start_word: span.start_word, end_word: span.end_word,
                content_version: genius_locus_kit::span_content_version::span_content_version(&source.text),
            }).collect();
            vectors.write_span_vectors(&drawer.id, MODEL_ID, &fixture.model_version, &rows, NOW)
                .expect("write existing serving span rows");
            captured.insert(source.key.clone(), drawer.id);
        }
    }
    (fixture, coordinator, handle, vectors, captured, vector_storage)
}

/// Captures `count` drawers in `room` (wing "engineering") and writes one stored span vector for each,
/// the state a span-encode batch leaves behind.
pub(super) fn add_encoded_drawers(coordinator: &EstateCoordinator, handle: &EstateHandle, vectors: &VectorStore,
    room: &str, count: usize, tag: &str, model_version: &str) -> Vec<String> {
    (0..count).map(|i| {
        let text = format!("keyed fold {tag} drawer {i} in {room} with enough words to be a source");
        let mut frame = CaptureFrame::new(&text, CaptureChannel::Typed, room, LatticeAnchor::udc("000"), "p05-tests", "p05-fixed");
        frame.wing = Some("engineering".into());
        let drawer = coordinator.estate_for(handle).unwrap().capture(frame, NOW).expect("capture keyed-fold drawer");
        vectors.write_span_vectors(&drawer.id, MODEL_ID, model_version,
            &[SpanVectorInput { index: 0, int8: vec![10 + i as i8, 20 + tag.len() as i8], scale: 0.1, start_word: 0, end_word: 8,
                content_version: genius_locus_kit::span_content_version::span_content_version(&text) }], NOW)
            .expect("write span vector");
        drawer.id
    }).collect()
}

/// Every lane checkpoint row, keyed by its checkpoint id.
pub(super) fn lane_checkpoints(coordinator: &EstateCoordinator, handle: &EstateHandle) -> HashMap<String, Vec<u8>> {
    let store = coordinator.centroid_checkpoint_store_for_tests(handle).unwrap();
    let stream = queuekit::StreamId("p05-container-centroids".into());
    store.payloads(&stream).unwrap().into_iter().filter_map(|bytes| {
        let value: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
        let space = value.get("accumulator")?.get("spaceId")?.as_str()?.to_string();
        let node = value.get("nodeId")?.as_str()?.to_string();
        Some((format!("lane:{}", corpus_kit::content_digest(&format!("{node}|{space}"))), bytes))
    }).collect()
}

/// Every member row, keyed by its id `"<source_id>|<lane key>"`.
pub(super) fn member_rows(coordinator: &EstateCoordinator, handle: &EstateHandle) -> HashMap<String, Vec<u8>> {
    let store = coordinator.centroid_checkpoint_store_for_tests(handle).unwrap();
    store.payloads_with_prefix(&queuekit::StreamId("p05-container-members".into()), "").unwrap()
        .into_iter().map(|(id, bytes)| (id.0, bytes)).collect()
}

/// Lane key -> the member sources of its live incarnation, restricted to `sources`.
pub(super) fn membership(coordinator: &EstateCoordinator, handle: &EstateHandle, sources: &[String]) -> HashMap<String, BTreeSet<String>> {
    let lanes: HashMap<String, i64> = lane_checkpoints(coordinator, handle).into_iter()
        .filter_map(|(key, bytes)| as_json(&bytes)["incarnation"].as_i64().map(|i| (key, i))).collect();
    let mut result: HashMap<String, BTreeSet<String>> = HashMap::new();
    for (id, bytes) in member_rows(coordinator, handle) {
        let Some((source, lane)) = id.split_once('|') else { continue };
        if !sources.iter().any(|s| s == source) { continue; }
        if lanes.get(lane).copied() != as_json(&bytes)["incarnation"].as_i64() { continue; }
        result.entry(lane.to_string()).or_default().insert(source.to_string());
    }
    result
}

/// Rewind both checkpoint streams to an earlier snapshot.
pub(super) fn rewind(coordinator: &EstateCoordinator, handle: &EstateHandle, lanes: &HashMap<String, Vec<u8>>, members: &HashMap<String, Vec<u8>>) {
    use queuekit::{CheckpointPrecondition, JobId, QueueCheckpointWrite, StreamId};
    let (lane_stream, member_stream) = (StreamId("p05-container-centroids".into()), StreamId("p05-container-members".into()));
    let write = |id: &str, stream: &StreamId, payload: Option<&Vec<u8>>| QueueCheckpointWrite {
        id: JobId(id.into()), stream: stream.clone(), precondition: CheckpointPrecondition::None, payload: payload.cloned() };
    let mut writes = Vec::new();
    for key in lane_checkpoints(coordinator, handle).keys() { if !lanes.contains_key(key) { writes.push(write(key, &lane_stream, None)); } }
    for (key, bytes) in lanes { writes.push(write(key, &lane_stream, Some(bytes))); }
    for id in member_rows(coordinator, handle).keys() { if !members.contains_key(id) { writes.push(write(id, &member_stream, None)); } }
    for (id, bytes) in members { writes.push(write(id, &member_stream, Some(bytes))); }
    let store = coordinator.centroid_checkpoint_store_for_tests(handle).unwrap();
    assert!(store.commit(&writes, substrate_types::hlc::HLC { physical_time: 1, logical_count: 0, node_id: 0 }).unwrap());
}

pub(super) fn as_json(bytes: &[u8]) -> serde_json::Value { serde_json::from_slice(bytes).unwrap() }
