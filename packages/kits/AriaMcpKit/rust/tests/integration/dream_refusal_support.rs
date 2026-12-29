use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};

use aria_mcp::estate_registry::{EstateOpening, EstateRegistry};
use corpus_kit::encoder::{EncoderError, EncoderModelSpec, Pooling, SpanEncoder};
use fact_extraction_kit::contract::{FactExtractionError, FactExtractionRequest, FactExtractionResponse, FactExtractor, FactExtractorKind, FactExtractorModelSpec};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;
use persistence_kit::{SqliteStorage, Storage};
use queuekit::PersistenceKitBackend;

use crate::scratch::ScratchDir;

pub(super) const NOW: i64 = 1_800_000_000_000;

struct StubEncoder { spec: EncoderModelSpec }
impl SpanEncoder for StubEncoder {
    fn spec(&self) -> &EncoderModelSpec { &self.spec }
    fn encode_query(&self, _: &str) -> Result<Vec<f32>, EncoderError> { Ok(vec![1.0, 0.0, 0.0, 0.0]) }
    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        Ok(spans.iter().map(|s| { let mut v = vec![0.0; 4]; v[s.len() % 4] = 1.0; v }).collect())
    }
}

pub(super) struct StubExtractor {
    spec: FactExtractorModelSpec,
    fail: bool,
    calls: Arc<AtomicUsize>,
}

impl StubExtractor {
    pub(super) fn new(model_id: &str, fail: bool, calls: Arc<AtomicUsize>) -> Self {
        Self { spec: FactExtractorModelSpec {
            provider_id: "stub-provider".into(), model_id: model_id.into(), model_version: "stub-v1".into(),
            schema_version: "kgfact-extraction-v1".into(), extractor_kind: FactExtractorKind::SpecializedModel,
            maximum_input_characters: 4096, maximum_facts_per_source: 8,
        }, fail, calls }
    }
}

impl FactExtractor for StubExtractor {
    fn spec(&self) -> &FactExtractorModelSpec { &self.spec }
    fn extract(&self, request: &FactExtractionRequest) -> Result<FactExtractionResponse, FactExtractionError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if self.fail { return Err(FactExtractionError::InferenceFailed("fixture inference failure".into())); }
        Ok(FactExtractionResponse {
            source_digest: request.source_digest.clone(), provider_id: self.spec.provider_id.clone(),
            model_id: self.spec.model_id.clone(), model_version: self.spec.model_version.clone(),
            schema_version: self.spec.schema_version.clone(), candidates: vec![],
        })
    }
}

// The equivalent fixture in drain_checkpoint_tests is private to that module.
pub(super) fn open_estate() -> (ScratchDir, EstateRegistry, PersistenceKitBackend) {
    let (dir, registry) = open_filed_estate();
    let handle = registry.default.handle;
    let mut coord = registry.coord.lock().unwrap();
    coord.provision_embedding_provider(&handle, "encoder").unwrap();
    coord.register_span_encoder(&handle, Arc::new(StubEncoder { spec: EncoderModelSpec {
        model_id: "drain-w4".into(), model_version: "1".into(), dim: 4, query_prefix: String::new(),
        doc_prefix: String::new(), pooling: Pooling::Mean, tokenizer_hash: "drain".into(), window_words: 60,
        overlap_divisor: 2, max_spans: 8, max_sequence: 512,
    } }));
    let cfg = coord.migration_storage(&handle).unwrap().configuration().queue_sibling("queue.sqlite").unwrap();
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(cfg).unwrap());
    let queue = PersistenceKitBackend::new(storage);
    drop(coord);
    (dir, registry, queue)
}

pub(super) fn open_filed_estate() -> (ScratchDir, EstateRegistry) {
    let dir = ScratchDir::new("dream-duty-refusal");
    let registry = EstateRegistry::new_sqlite_with(&dir.join("estate.sqlite").display().to_string(), "dream-duty-refusal", EstateOpening::TRANSIENT, persistence_kit::EstateEncryptionConfig::plaintext()).unwrap();
    let handle = registry.default.handle;
    let mut coord = registry.coord.lock().unwrap();
    let frames = (0..10).map(|i| {
        let mut frame = CaptureFrame::new(&format!("drain drawer {i} harbour ferry tide crossing lantern orchard"),
            CaptureChannel::Typed, &format!("room-{i}"), LatticeAnchor::udc("000"), "drain", "deterministic");
        frame.wing = Some("bench".into());
        frame
    }).collect();
    coord.capture_batch(&handle, frames, NOW).unwrap();
    coord.await_encode_drain(&handle).unwrap();
    drop(coord);
    (dir, registry)
}
