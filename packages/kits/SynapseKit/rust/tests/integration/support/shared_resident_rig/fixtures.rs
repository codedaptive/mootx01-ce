//! Payload and item-set fixtures, and the storage and scratch-dir openers.

use super::*;

/// Deterministic binary engram for index i, spread across all four blocks.
pub(crate) fn engram(i: usize) -> Engram {
    let u = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    Engram::new(u, u ^ 0xFFFF_0000_FFFF_0000, (u << 1) | 1, !u)
}

fn input(model: &str, item: &str, engram_index: usize) -> VectorPayloadInput {
    VectorPayloadInput {
        item_id: item.to_string(),
        vector_index: 0,
        payload: VectorPayload::from_engram(&engram(engram_index)),
        model_id: model.to_string(),
        model_version: "1.0.0".to_string(),
        filed_at_ms: FILED_AT,
    }
}

pub(super) fn inputs(model: &str, items: &[(String, usize)]) -> Vec<VectorPayloadInput> {
    items.iter().map(|(item, index)| input(model, item, *index)).collect()
}

pub(super) fn committed_items() -> Items {
    (0..COMMITTED).map(|i| (format!("chunk-{i}"), i)).collect()
}

/// The window's rows: a replacement of chunk-0, then `count` new rows.
pub(super) fn window_items(count: usize) -> Items {
    std::iter::once(("chunk-0".to_string(), 5_000))
        .chain((0..count).map(|i| (format!("win-{i}"), 1_000 + i)))
        .collect()
}

/// Rows staged by a caller transaction that rolls back.
pub(super) fn aborted_items() -> Items {
    (0..3).map(|i| (format!("aborted-{i}"), 30_000 + i)).collect()
}

pub(super) fn inner_storage() -> Arc<dyn Storage> {
    Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()))
}

pub(super) fn open_schema(storage: &Arc<dyn Storage>) {
    storage.open(&VectorStore::schema_declaration()).expect("open schema");
}
