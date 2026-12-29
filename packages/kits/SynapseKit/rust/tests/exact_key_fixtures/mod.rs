use engram_lib::Engram;
use persistence_kit::{inmemory::InMemoryStorage, RowStore, Storage, TypedValue};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use synapsekit::{VectorExactKey, VectorPayload, VectorStore};
use uuid::Uuid;

pub(crate) fn fresh_store() -> (VectorStore, Arc<dyn Storage>) {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    (VectorStore::open(Arc::clone(&storage)).expect("open"), storage)
}

pub(crate) fn put(store: &VectorStore, item: &str, index: u32, model: &str, version: &str) {
    let payload = VectorPayload::from_engram(&Engram::new(u64::from(index) + 1, 3, 5, 7));
    store.add_payload(item, index, &payload, model, version, 1_700_000_000_000).expect("add_payload");
}

pub(crate) fn raw_row(rows: &dyn RowStore, cells: &[(&str, TypedValue)], omitting: &[&str]) {
    let mut values = BTreeMap::from([
        ("id".to_string(), TypedValue::Uuid(Uuid::new_v4())),
        ("item_id".to_string(), text("x")),
        ("vector_index".to_string(), TypedValue::Int(0)),
        ("model_id".to_string(), text("m")),
        ("model_version".to_string(), text("v1")),
        ("kind".to_string(), TypedValue::Int(0)),
        ("dim".to_string(), TypedValue::Int(256)),
        ("payload".to_string(), TypedValue::Blob(vec![0xAB; 32])),
        ("scale".to_string(), TypedValue::Null),
        ("filed_at".to_string(), TypedValue::Timestamp(1_700_000_000_000)),
        ("generation".to_string(), TypedValue::Int(0)),
    ]);
    values.extend(cells.iter().map(|(column, value)| (column.to_string(), value.clone())));
    for column in omitting {
        values.remove(*column);
    }
    rows.insert("vectors", values).expect("insert raw row");
}

pub(crate) fn text(value: &str) -> TypedValue {
    TypedValue::Text(value.to_string())
}

pub(crate) fn keys(expected: &[(&str, u32, &str)]) -> BTreeSet<VectorExactKey> {
    expected.iter().map(|(item, index, model)| VectorExactKey::new(*item, *index, *model)).collect()
}
