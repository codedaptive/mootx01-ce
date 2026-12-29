// codechi:test rit
//! The encoder and fact-extractor model stores' blocks write through the
//! block's own handle (PERSISTENCEKIT_SPEC B-2a), so each is one transaction
//! on every backend, PostgreSQL included. `BlockHandleOnlyStorage` refuses a
//! write made through the storage's outer row store while a block is open: a
//! block that still wrote through `storage.row_store()` fails here.

use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::encoder_model_store::{EncoderModelRow, EncoderModelStore, Pooling};
use locus_kit::fact_extractor_model_store::{FactExtractorModelRow, FactExtractorModelStore};
use persistence_kit::test_support::BlockHandleOnlyStorage;
use persistence_kit::Storage;
use std::collections::BTreeMap;
use std::sync::Arc;

const NOW: i64 = 1_700_000_000;

fn wrapped() -> Arc<dyn Storage> {
    let store = InMemoryDrawerStore::new(NOW, None).expect("store");
    Arc::new(BlockHandleOnlyStorage::new(store.storage().expect("storage")))
}

fn encoder(model_id: &str) -> EncoderModelRow {
    EncoderModelRow {
        model_id: model_id.to_string(),
        model_version: "r1".to_string(),
        dim: 384,
        query_prefix: String::new(),
        doc_prefix: String::new(),
        pooling: Pooling::Mean,
        tokenizer_hash: "sha256-of-vocab".to_string(),
        window_words: 60,
        overlap_divisor: 2,
        max_spans: 32,
        max_sequence: 256,
        state_bitmap: 0,
    }
}

fn recipe(recipe_id: &str) -> FactExtractorModelRow {
    FactExtractorModelRow {
        recipe_id: recipe_id.into(),
        provider_id: "test-provider".into(),
        model_id: "test-model".into(),
        model_version: "r1".into(),
        schema_version: "kgfact-extraction-v1".into(),
        extractor_kind: "closure".into(),
        maximum_input_characters: 16_384,
        maximum_facts_per_source: 16,
        state_bitmap: 0,
    }
}

#[test]
fn encoder_activation_writes_through_the_block_handle() {
    let registry = EncoderModelStore::new(wrapped());
    registry.upsert(&encoder("minilm-l6-v2-w60")).unwrap();
    registry.activate("minilm-l6-v2-w60").unwrap();
    assert_eq!(registry.active().unwrap().expect("active").model_id, "minilm-l6-v2-w60");
}

#[test]
fn fact_extractor_blocks_write_through_the_block_handle() {
    let registry = FactExtractorModelStore::new(wrapped());
    registry.upsert(&recipe("a")).unwrap();
    registry.activate_preserving_completed("a", false).unwrap();
    registry
        .record_template_bits("a", &BTreeMap::from([("age".to_string(), 0i64), ("birthday".to_string(), 2)]))
        .unwrap();
    assert_eq!(registry.active().unwrap().expect("active").recipe_id, "a");
}
