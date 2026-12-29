//! Exact-key batch mutation coverage (vector representation ownership gate).
//!
//! Proves the property the migration relies on: ONE model partition can
//! contain retained/shared keys and removed keys side by side, and scoped
//! mutation touches exactly the addressed keys with no collateral
//! mutation — the byte-identical survival of unaddressed rows is
//! asserted, not assumed.

mod delete_vectors;
mod reconcile;

use engram_lib::Engram;
use persistence_kit::{inmemory::InMemoryStorage, Storage, TypedValue};
use std::collections::BTreeMap;
use std::sync::Arc;
use uuid::Uuid;
use synapsekit::{
    VectorExactKey, VectorKind, VectorPayload, VectorPayloadInput, VectorStore,
};

const NOW: i64 = 1_700_000_000_000;

fn fresh_store() -> (VectorStore, Arc<dyn Storage>) {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store = VectorStore::open(Arc::clone(&storage)).expect("open");
    (store, storage)
}

fn engram(seed: u64) -> Engram {
    Engram::new(seed, seed.wrapping_mul(3), seed.wrapping_mul(5), seed.wrapping_mul(7))
}

fn binary_input(item: &str, model: &str, seed: u64) -> VectorPayloadInput {
    VectorPayloadInput {
        item_id: item.to_string(),
        vector_index: 0,
        payload: VectorPayload::from_engram(&engram(seed)),
        model_id: model.to_string(),
        model_version: "1.0.0".to_string(),
        filed_at_ms: NOW,
    }
}

fn float_input(item: &str, model: &str, floats: &[f32]) -> VectorPayloadInput {
    VectorPayloadInput {
        item_id: item.to_string(),
        vector_index: 1,
        payload: VectorPayload::from_f32(floats),
        model_id: model.to_string(),
        model_version: "1.0.0".to_string(),
        filed_at_ms: NOW,
    }
}

/// Canonical baseline of every vector row: (model|item|index) → payload hex.
fn row_baseline(storage: &Arc<dyn Storage>) -> BTreeMap<String, String> {
    let rows = storage
        .row_store()
        .query("vectors", None, &[], None, None)
        .expect("query vectors");
    let mut out = BTreeMap::new();
    for row in rows {
        let item = match row.get("item_id") {
            Some(TypedValue::Text(t)) => t.clone(),
            _ => continue,
        };
        let index = match row.get("vector_index") {
            Some(TypedValue::Int(i)) => *i,
            _ => continue,
        };
        let model = match row.get("model_id") {
            Some(TypedValue::Text(t)) => t.clone(),
            _ => continue,
        };
        let payload = match row.get("payload") {
            Some(TypedValue::Blob(bytes)) => bytes
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>(),
            _ => String::new(),
        };
        out.insert(format!("{model}|{item}|{index}"), payload);
    }
    out
}

// VectorKind referenced so the int8-reject contract stays visible at the
// use site even though these tests exercise only binary/float payloads.
#[allow(dead_code)]
fn kind_witness() -> VectorKind {
    VectorKind::Binary
}
