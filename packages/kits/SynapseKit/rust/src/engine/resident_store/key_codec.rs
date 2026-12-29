//! The sidecar's `VectorRecordKey` encoding.

use super::*;

// ── Key encode / decode ───────────────────────────────────────────────────

/// Encode a VectorRecordKey as:
///   4B LE len(item_id) | item_id UTF-8
///   4B LE vector_index
///   4B LE len(model_id) | model_id UTF-8
///   4B LE len(model_version) | model_version UTF-8
pub(super) fn encode_key(key: &VectorRecordKey, buf: &mut Vec<u8>) {
    let item_id = key.item_id.as_bytes();
    buf.extend_from_slice(&(item_id.len() as u32).to_le_bytes());
    buf.extend_from_slice(item_id);
    buf.extend_from_slice(&key.vector_index.to_le_bytes());
    let model_id = key.model_id.as_bytes();
    buf.extend_from_slice(&(model_id.len() as u32).to_le_bytes());
    buf.extend_from_slice(model_id);
    let model_version = key.model_version.as_bytes();
    buf.extend_from_slice(&(model_version.len() as u32).to_le_bytes());
    buf.extend_from_slice(model_version);
}

/// Decode a VectorRecordKey from `data[pos..]`. Returns (key, bytes_consumed).
pub(super) fn decode_key(data: &[u8], pos: usize) -> Result<(VectorRecordKey, usize), SynapseKitError> {
    let mut p = pos;

    let item_id = read_utf8_string(data, p)?;
    p += 4 + item_id.len();

    check_bounds(data, p, 4, "vector_index")?;
    let vector_index = read_le_u32(data, p)?;
    p += 4;

    let model_id = read_utf8_string(data, p)?;
    p += 4 + model_id.len();

    let model_version = read_utf8_string(data, p)?;
    p += 4 + model_version.len();

    Ok((
        VectorRecordKey::new(item_id, vector_index, model_id, model_version),
        p - pos,
    ))
}
