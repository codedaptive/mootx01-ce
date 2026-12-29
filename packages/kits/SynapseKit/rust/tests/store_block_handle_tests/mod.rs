//! Every VectorStore block writes through the block's own handle
//! (PERSISTENCEKIT_SPEC B-2a), so its rows are in the transaction on every
//! backend, PostgreSQL included. `BlockHandleOnlyStorage` refuses a write made
//! through the storage's outer row store while a block is open: a block that
//! still wrote through `storage.row_store()` fails here.

mod block_handle_writes;
mod caller_transaction;

use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::test_support::BlockHandleOnlyStorage;
use persistence_kit::{with_transaction, Column, IsolationLevel, RowStore, Storage, StoragePredicate, TypedValue};
use std::sync::Arc;
use synapsekit::{FloatMetric, SpanVectorInput, VectorExactKey, VectorPayload, VectorPayloadInput, VectorStore};
use uuid::Uuid;

const NOW: i64 = 1_757_000_000;

/// The inner storage (for assertions) and the wrapped one the store uses.
fn storages() -> (Arc<dyn Storage>, Arc<dyn Storage>) {
    let base: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    base.open(&VectorStore::schema_declaration()).expect("open schema");
    let wrapped: Arc<dyn Storage> = Arc::new(BlockHandleOnlyStorage::new(base.clone()));
    (base, wrapped)
}

fn input(item: &str, model: &str) -> VectorPayloadInput {
    VectorPayloadInput {
        item_id: item.to_string(),
        vector_index: 0,
        payload: VectorPayload::from_f32(&[0.1, 0.2, 0.3]),
        model_id: model.to_string(),
        model_version: "1.0.0".to_string(),
        filed_at_ms: NOW,
    }
}

fn count(storage: &Arc<dyn Storage>, table: &str) -> usize {
    storage.row_store().count(table, None).unwrap()
}
