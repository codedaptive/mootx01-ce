//! Encoder span rows in the vectors table (ENCODER_RERANK_CONTRACT §3):
//! write_span_vectors / span_vectors / delete_span_vectors /
//! reclaim_retired_vector_rows.
//!
//! Failure modes pinned:
//!   1. Round trip: 3 spans written under one item come back in index order
//!      with their i8 bytes, scale and ext bounds intact.
//!   2. Replace, never append: a second write with 2 spans leaves exactly 2
//!      rows; a rejected write leaves the prior set in place.
//!   3. Reclaim: retired-model rows and non-serving generations go; serving
//!      rows of a live model survive.

mod writes;
mod reclaim;

use persistence_kit::predicate::StoragePredicate;
use persistence_kit::types::TypedValue;
use persistence_kit::{inmemory::InMemoryStorage, Storage};
use std::collections::BTreeMap;
use std::sync::Arc;
use synapsekit::engine::payload::VectorPayload;
use synapsekit::{SpanVectorInput, StrictSpanVectorMalformedRow, VectorStore};
use uuid::Uuid;

/// The store and the storage it wraps (the same `Arc`), so a test can write
/// a raw row the public API never produces.
fn make_store() -> (VectorStore, Arc<dyn Storage>) {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    storage.open(&VectorStore::schema_declaration()).expect("open schema");
    (VectorStore::new(Arc::clone(&storage), None), storage)
}

fn span(index: u32, int8: Vec<i8>, scale: f32, start: usize, end: usize) -> SpanVectorInput {
    SpanVectorInput {
        index,
        int8,
        scale,
        start_word: start,
        end_word: end,
        content_version: format!("cv-{index}"),
    }
}

const NOW: i64 = 1_757_000_000_000;
