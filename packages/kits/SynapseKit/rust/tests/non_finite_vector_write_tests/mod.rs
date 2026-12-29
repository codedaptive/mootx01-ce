//! Finite floats only (SYNAPSEKIT_SPEC B-13g): every float write path refuses a
//! NaN or infinite float with `SynapseKitError::NonFiniteVector` before any row
//! is written, and a batch holding one such vector writes nothing.
//!
//! Failure modes pinned:
//!   1. A Float32 payload carrying NaN or ±infinity reaches the table through
//!      add_payload / add_payloads / replace_model_vectors / reconcile_model_vectors.
//!   2. A batch with one bad vector writes its good vectors anyway.
//!   3. A container centroid, an RI representation, an Int8 payload scale or a
//!      span scale that is not finite is stored or refused with a different error.
//!   4. A binary write is refused by the check (binary bytes are not floats).

mod payload_writes;
mod model_container_span_writes;

use engram_lib::Engram;
use persistence_kit::{inmemory::InMemoryStorage, Storage};
use std::collections::HashMap;
use std::sync::Arc;
use synapsekit::engine::payload::{VectorKind, VectorPayload};
use synapsekit::{
    ContainerVectorWrite, RIRepresentation, SpanVectorInput, SpanVectorWrite, SynapseKitError,
    VectorPayloadInput, VectorStore,
};
use uuid::Uuid;

const NOW: i64 = 1_800_000_000;

fn make_store() -> VectorStore {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    storage.open(&VectorStore::schema_declaration()).expect("open schema");
    VectorStore::new(storage, None)
}

fn is_non_finite<T: std::fmt::Debug>(result: Result<T, SynapseKitError>) -> bool {
    matches!(result, Err(SynapseKitError::NonFiniteVector(_)))
}

fn float_input(item: &str, values: &[f32]) -> VectorPayloadInput {
    VectorPayloadInput {
        item_id: item.to_string(),
        vector_index: 0,
        payload: VectorPayload::from_f32(values),
        model_id: "f-m".to_string(),
        model_version: "1".to_string(),
        filed_at_ms: NOW,
    }
}

fn stored(store: &VectorStore, item: &str, model: &str) -> bool {
    store.get_payload(item, 0, model).unwrap().is_some()
}
