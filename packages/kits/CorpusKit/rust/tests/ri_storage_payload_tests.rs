// codechi:test rit
//! Whole-record float rows are stored through `RIRepresentation::storage_payload`
//! on every CorpusContentEngine write path, so both ports persist the same bytes
//! for each RI identity. Expected
//! bytes come from the shared P02 representation fixture. The recompose path
//! also files its row at the record's capture date (S-202).

use corpus_kit::{
    CorpusContentConfiguration, CorpusContentEngine, CorpusContentSource, CorpusContentStore,
    CorpusDocumentStore, CorpusIndexUnitPolicy, CorpusOperatingMode, EmbeddingModelConfig,
};
use engram_lib::Engram;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{
    BackendConfiguration, Column, EstateConfiguration, Storage, StoragePredicate, TypedValue,
};
use serde::Deserialize;
use std::sync::Arc;
use synapsekit::{EmbeddingProvider, SynapseKitError, VectorKind, VectorPayload};
use uuid::Uuid;

const NOW: i64 = 1_700_000_000_000;
const ID: &str = "ri-record";

#[derive(Deserialize)]
struct Known { prefix: Vec<f32> }
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoragePayloadCase {
    model_id: String, dimensions: usize, kind: String,
    prefix_hex: String, byte_count: usize, scale_bits: Option<u32>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Fixture { known_quantization: Known, storage_payload: Vec<StoragePayloadCase> }

fn fixture() -> Fixture {
    serde_json::from_str(include_str!(
        "../../../GeniusLocusKit/Tests/Fixtures/adr032033/P02-representations.json")).unwrap()
}

/// Returns the fixture prefix zero-extended to the case's dimensions for every
/// text, so the stored payload is fully determined by the fixture.
struct FixtureVectorProvider { model_id: String, vector: Vec<f32> }
impl EmbeddingProvider for FixtureVectorProvider {
    fn model_id(&self) -> &str { &self.model_id }
    fn model_version(&self) -> &str { "1.1.0" }
    fn embed(&self, _text: &str) -> Result<Engram, SynapseKitError> { Ok(Engram::ZERO) }
    fn embed_float(&self, _text: &str) -> Result<Vec<f32>, SynapseKitError> { Ok(self.vector.clone()) }
}

fn engine_for(case: &StoragePayloadCase, prefix: &[f32]) -> CorpusContentEngine {
    engine_on(case, prefix, NOW).0
}

/// An engine whose one document was captured at `captured_at_millis`, with the storage it writes.
fn engine_on(
    case: &StoragePayloadCase,
    prefix: &[f32],
    captured_at_millis: i64,
) -> (CorpusContentEngine, Arc<dyn Storage>) {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(
        EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory)));
    crate::common::schema_store::migrate_standalone_profile(storage.as_ref(), false);
    let store = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
    store.put("random indexing storage payload parity", ID, captured_at_millis).expect("put");
    let mut vector = prefix.to_vec();
    vector.resize(case.dimensions, 0.0);
    let engine = CorpusContentEngine::open(
        Arc::clone(&storage),
        CorpusContentConfiguration::new(CorpusOperatingMode::Standalone, CorpusIndexUnitPolicy::WholeContent)
            .expect("configuration"),
        store as Arc<dyn CorpusContentSource>,
        vec![EmbeddingModelConfig::Pretrained {
            provider: Box::new(FixtureVectorProvider { model_id: case.model_id.clone(), vector }),
        }],
    )
    .expect("open engine");
    (engine, storage)
}

fn stored(engine: &CorpusContentEngine, model_id: &str) -> VectorPayload {
    let (_, vectors, _) = engine.scoped_lsa_resources();
    vectors.get_payload(ID, 1, model_id).expect("read").expect("float row stored")
}

fn assert_fixture_bytes(payload: &VectorPayload, case: &StoragePayloadCase, path: &str) {
    let kind = if case.kind == "int8" { VectorKind::Int8 } else { VectorKind::Float32 };
    let prefix: Vec<u8> = (0..case.prefix_hex.len()).step_by(2)
        .map(|i| u8::from_str_radix(&case.prefix_hex[i..i + 2], 16).unwrap()).collect();
    assert_eq!(payload.kind, kind, "{path} {}", case.model_id);
    assert_eq!(payload.dim as usize, case.dimensions, "{path} {}", case.model_id);
    assert_eq!(payload.scale.map(f32::to_bits), case.scale_bits, "{path} {}", case.model_id);
    assert_eq!(payload.bytes.len(), case.byte_count, "{path} {}", case.model_id);
    assert_eq!(&payload.bytes[..prefix.len()], prefix.as_slice(), "{path} {}", case.model_id);
    assert!(payload.bytes[prefix.len()..].iter().all(|b| *b == 0), "{path} {}", case.model_id);
}

#[test]
fn index_path_stores_fixture_bytes_for_every_model() {
    let f = fixture();
    for case in &f.storage_payload {
        let engine = engine_for(case, &f.known_quantization.prefix);
        engine.reindex(NOW).expect("reindex");
        assert_fixture_bytes(&stored(&engine, &case.model_id), case, "index");
    }
}

#[test]
fn recompose_path_stores_fixture_bytes_for_every_model() {
    let f = fixture();
    for case in &f.storage_payload {
        let engine = engine_for(case, &f.known_quantization.prefix);
        assert!(engine.recompose_dense_vector(ID).expect("recompose"));
        assert_fixture_bytes(&stored(&engine, &case.model_id), case, "recompose");
    }
}

/// S-202: the public recompose verb files the float row it rewrites at the record's capture
/// date. The document is captured long before the recompose runs, so a row filed at the
/// recompose instant fails. The float row must exist for every model: a provider that wrote no
/// row cannot pass.
#[test]
fn recompose_path_files_the_float_row_at_the_record_capture_date() {
    const CAPTURED: i64 = 1_000_000;
    let f = fixture();
    for case in &f.storage_payload {
        let (engine, storage) = engine_on(case, &f.known_quantization.prefix, CAPTURED);
        assert!(engine.recompose_dense_vector(ID).expect("recompose"));
        // The float row exists for this model.
        let _ = stored(&engine, &case.model_id);
        let rows = storage
            .row_store()
            .query(
                "vectors",
                Some(&StoragePredicate::Eq(Column::new("vectors", "item_id"), TypedValue::Text(ID.to_string()))),
                &[], None, None,
            )
            .expect("read the vector rows");
        assert!(!rows.is_empty(), "recompose wrote no vector row for {}", case.model_id);
        for row in &rows {
            assert_eq!(
                row.get("filed_at"),
                Some(&TypedValue::Timestamp(CAPTURED)),
                "{}: the recomposed row must be filed at the capture date, not the recompose instant",
                case.model_id
            );
        }
    }
}
