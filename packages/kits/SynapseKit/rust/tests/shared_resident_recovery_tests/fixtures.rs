//! Payload and item-set fixtures the recovery tests share.

use super::*;

/// Deterministic binary engram for index i, spread across all four blocks.
pub(super) fn engram(i: usize) -> Engram {
    let u = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    Engram::new(u, u ^ 0xFFFF_0000_FFFF_0000, (u << 1) | 1, !u)
}

pub(super) fn input(model: &str, item: &str, engram_index: usize) -> VectorPayloadInput {
    VectorPayloadInput {
        item_id: item.to_string(),
        vector_index: 0,
        payload: VectorPayload::from_engram(&engram(engram_index)),
        model_id: model.to_string(),
        model_version: "1.0.0".to_string(),
        filed_at_ms: FILED_AT,
    }
}

/// A float32 payload for `item`, the same row shape as `input`.
pub(super) fn float_input(model: &str, item: &str, vector: &[f32]) -> VectorPayloadInput {
    VectorPayloadInput {
        payload: VectorPayload::from_f32(vector),
        ..input(model, item, 0)
    }
}

pub(super) fn inputs(model: &str, items: &[(String, usize)]) -> Vec<VectorPayloadInput> {
    items.iter().map(|(item, index)| input(model, item, *index)).collect()
}

pub(super) fn names(items: &Items) -> BTreeSet<String> {
    items.iter().map(|(item, _)| item.clone()).collect()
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

/// Rows staged by a caller transaction that commits.
pub(super) fn transactional_items() -> Items {
    (0..3).map(|i| (format!("txn-{i}"), 7_000 + i)).collect()
}

/// Rows of a shadow generation for `SHADOW_MODEL`.
pub(super) fn shadow_items() -> Items {
    (0..SHADOW_ROWS).map(|i| (format!("shadow-{i}"), 40_000 + i)).collect()
}

/// Rows staged by a caller transaction that rolls back: new rows, and a replacement of chunk-0.
pub(super) fn staged_items(count: usize) -> Items {
    let mut items: Items = (0..count).map(|i| (format!("staged-{i}"), 100 + i)).collect();
    items.push(("chunk-0".to_string(), 900));
    items
}

/// One nonbinary payload per kind, each replacing the chunk-0 position's binary engram.
pub(super) fn nonbinary_payloads() -> [VectorPayload; 2] {
    [
        VectorPayload::from_f32(&[0.5, -0.25, 0.75, 1.0]),
        VectorPayload { kind: VectorKind::Int8, dim: 4, bytes: vec![1, 2, 3, 4], scale: Some(0.5) },
    ]
}

/// The resident binary array a store scans: slot count, keys, tombstone bits and bytes.
pub(super) fn resident_state(store: &VectorStore) -> (usize, Vec<VectorRecordKey>, Vec<u64>, Vec<u8>) {
    let array = store.resident_snapshot_for_testing();
    (array.count, array.keys, array.tombstones, array.storage)
}

pub(super) fn inner_storage() -> Arc<dyn Storage> {
    Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()))
}

pub(super) fn open_schema(storage: &Arc<dyn Storage>) {
    storage.open(&VectorStore::schema_declaration()).expect("open schema");
}
