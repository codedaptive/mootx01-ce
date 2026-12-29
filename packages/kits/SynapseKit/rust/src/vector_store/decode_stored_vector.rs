//! `decode_stored_vector` and its light form: decode a `vectors` row.

use super::*;

pub(super) fn decode_stored_vector(
    row: &persistence_kit::StorageRow,
) -> Result<Option<StoredVector>, SynapseKitError> {
    // SQLite stores `id` as TEXT but decodes declared UUID columns as `Uuid`;
    // InMemory preserves the inserted `Uuid`. The `Text` arm also accepts UUID
    // strings from legacy or untyped rows, rejecting strings that do not parse.
    let id = match row.get("id") {
        Some(TypedValue::Uuid(u)) => u.to_string(),
        Some(TypedValue::Text(s)) => match Uuid::parse_str(s) {
            Ok(u) => u.to_string(),
            Err(_) => return Ok(None),
        },
        _ => return Ok(None),
    };
    let item_id = match row.get("item_id") {
        Some(TypedValue::Text(s)) => s.clone(),
        _ => return Ok(None),
    };
    let Some(TypedValue::Int(raw_index)) = row.get("vector_index") else { return Ok(None) };
    let Ok(vector_index) = u32::try_from(*raw_index) else { return Ok(None) };
    let model_id = match row.get("model_id") {
        Some(TypedValue::Text(s)) => s.clone(),
        _ => return Ok(None),
    };
    let model_version = match row.get("model_version") {
        Some(TypedValue::Text(s)) => s.clone(),
        _ => return Ok(None),
    };
    // Decode failures (malformed int8 row, missing columns) skip the row rather
    // than propagating an error.
    let payload = match decode_payload(row) {
        Ok(p) => p,
        Err(_) => return Ok(None),
    };
    // StoredVector still carries an Engram for the convenience API.
    // Only Binary payloads can produce a StoredVector; other kinds
    // are accessible via the get_payload path.
    let engram = match payload.as_engram() {
        Ok(e) => e,
        Err(_) => return Ok(None),
    };
    // InMemory preserves `Timestamp`; SQLite decodes ISO8601 text in a declared
    // Timestamp column as `TypedValue::Timestamp`. The `Int` arm accepts legacy
    // or untyped integer values; either arm passes the stored i64 through unchanged.
    let filed_at = match row.get("filed_at") {
        Some(TypedValue::Timestamp(t)) => *t,
        Some(TypedValue::Int(i)) => *i,
        _ => return Ok(None),
    };
    // Rows without a generation (or InMemory databases replaying migrations) default
    // to 0, the baseline serving generation.
    let generation = match row.get("generation") {
        Some(TypedValue::Int(v)) => *v,
        _ => 0,
    };
    Ok(Some(StoredVector {
        id,
        item_id,
        vector_index,
        model_id,
        model_version,
        engram,
        filed_at,
        generation,
    }))
}

/// Lightweight decode: extract only (VectorRecordKey, bytes) from a row.
///
/// Used by `fetch_all_binary_records` to build the resident array. Does
/// not attempt to decode the Engram — just extracts the raw bytes from the
/// `payload` column and the key fields. Only processes Binary rows of 32 bytes.
pub(super) fn decode_stored_vector_light(
    row: &persistence_kit::StorageRow,
) -> Result<Option<(VectorRecordKey, Vec<u8>)>, SynapseKitError> {
    let item_id = match row.get("item_id") {
        Some(TypedValue::Text(s)) => s.clone(),
        _ => return Ok(None),
    };
    let Some(TypedValue::Int(raw_index)) = row.get("vector_index") else { return Ok(None) };
    let Ok(vector_index) = u32::try_from(*raw_index) else { return Ok(None) };
    let model_id = match row.get("model_id") {
        Some(TypedValue::Text(s)) => s.clone(),
        _ => return Ok(None),
    };
    let model_version = match row.get("model_version") {
        Some(TypedValue::Text(s)) => s.clone(),
        _ => return Ok(None),
    };
    let bytes = match row.get("payload") {
        Some(TypedValue::Blob(b)) => b.clone(),
        _ => return Ok(None),
    };
    let kind_raw = match row.get("kind") {
        Some(TypedValue::Int(v)) => *v,
        _ => return Ok(None),
    };
    if kind_raw != VectorKind::Binary.raw() || bytes.len() != 32 {
        return Ok(None);
    }
    let key = VectorRecordKey::new(item_id, vector_index, model_id, model_version);
    Ok(Some((key, bytes)))
}
