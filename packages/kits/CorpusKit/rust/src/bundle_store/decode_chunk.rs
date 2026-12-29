// decode_chunk.rs: `decode_chunk`, the tolerant chunk row decoder every chunk read shares.

use crate::chunk::Chunk;
use persistence_kit::{StorageRow, TypedValue};
use std::collections::BTreeMap;
use substrate_types::hlc::HLC;
use uuid::Uuid;

pub(super) fn decode_chunk(row: &StorageRow) -> Option<Chunk> {
    // The `id` column is TEXT in SQLite (no native UUID column type), so the
    // SQLite backend returns it as `Text`; the InMemory backend keeps the inserted
    // `Uuid`. Both representations are accepted, because a row that matches
    // neither arm returns None: every list read (`get_many`, `chunks_for_source`,
    // `all_chunks`, `active_chunks_limited`) drops that row, and `get` returns
    // `Ok(None)`, reporting the chunk as absent. Rejecting one backend's form
    // would drop that backend's persisted chunks.
    let id = match row.get("id") {
        Some(TypedValue::Uuid(u)) => *u,
        Some(TypedValue::Text(s)) => match Uuid::parse_str(s) {
            Ok(u) => u,
            Err(_) => return None,
        },
        _ => return None,
    };
    let source_id = match row.get("source_id") {
        Some(TypedValue::Text(s)) => s.clone(),
        _ => return None,
    };
    let start_offset = match row.get("start_offset") {
        Some(TypedValue::Int(i)) => *i as usize,
        _ => return None,
    };
    let length = match row.get("length") {
        Some(TypedValue::Int(i)) => *i as usize,
        _ => return None,
    };
    let text = match row.get("text") {
        Some(TypedValue::Text(s)) => s.clone(),
        _ => return None,
    };
    // hlc: built from the full-width columns, which every backend returns as `Int`. The packed
    // `hlc` column keeps 40 bits of physical time, so it cannot rebuild the stamp. A row whose
    // columns are missing or out of range returns None, which every list read drops and `get`
    // reports as absent, as for `id` above.
    let hlc = match (row.get("physical_time"), row.get("logical_count"), row.get("node_id")) {
        (Some(TypedValue::Int(physical)), Some(TypedValue::Int(logical)), Some(TypedValue::Int(node))) => {
            HLC::new(*physical, i32::try_from(*logical).ok()?, i32::try_from(*node).ok()?)
        }
        _ => return None,
    };
    // metadata: a JSON column reads back as `Json` on InMemory and `Blob` (raw
    // JSON bytes) on SQLite. Accept both; absent/unparseable is an empty map.
    let metadata: BTreeMap<String, String> = match row.get("metadata") {
        Some(TypedValue::Json(bytes)) | Some(TypedValue::Blob(bytes)) => {
            serde_json::from_slice(bytes).unwrap_or_default()
        }
        _ => BTreeMap::new(),
    };
    Some(Chunk::new(
        id,
        source_id,
        start_offset,
        length,
        text,
        hlc,
        metadata,
    ))
}
