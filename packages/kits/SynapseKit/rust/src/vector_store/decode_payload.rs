//! `decode_payload`: decode a `VectorPayload` from a storage row.

use super::*;

// ── Row decode helpers ────────────────────────────────────────────────────

/// Decode a `VectorPayload` from a storage row.
///
/// Returns `Err(DecodingFailure)` when a required column is missing or malformed.
///
/// An Int8 row (SYNAPSEKIT_SPEC §I-4a) is malformed when its `scale` is
/// NULL or its byte count differs from `dim`: the ratified policy stores
/// exactly `dim` bytes and a per-vector scale, and a row without them
/// cannot be dequantised, so it decodes as `Err(DecodingFailure)` like any
/// other undecodable row. A Float32 row is malformed when its byte count is
/// not `dim × 4` (the SPEC error table names such a row as one that failed to
/// decode), so it decodes as `Err(DecodingFailure)` too.
pub(super) fn decode_payload(
    row: &persistence_kit::StorageRow,
) -> Result<VectorPayload, SynapseKitError> {
    let kind_raw = match row.get("kind") {
        Some(TypedValue::Int(v)) => *v,
        _ => return Err(SynapseKitError::DecodingFailure("missing kind column".to_string())),
    };
    let kind = VectorKind::from_raw(kind_raw)
        .ok_or_else(|| SynapseKitError::DecodingFailure(format!("unknown VectorKind {kind_raw}")))?;
    let dim = match row.get("dim") {
        Some(TypedValue::Int(v)) if *v >= 0 && *v <= u32::MAX as i64 => *v as u32,
        _ => return Err(SynapseKitError::DecodingFailure("missing dim column".to_string())),
    };
    let bytes = match row.get("payload") {
        Some(TypedValue::Blob(b)) => b.clone(),
        _ => return Err(SynapseKitError::DecodingFailure("missing payload column".to_string())),
    };
    let scale = match row.get("scale") {
        Some(TypedValue::Float(f)) => Some(*f as f32),
        Some(TypedValue::Null) | None => None,
        _ => None,
    };
    // Int8 rows carry exactly `dim` bytes and a non-null scale (§I-4a);
    // anything else cannot be dequantised and is rejected like a missing column.
    if kind == VectorKind::Int8 && (scale.is_none() || bytes.len() != dim as usize) {
        return Err(SynapseKitError::DecodingFailure(format!(
            "int8 row must carry {dim} bytes and a scale (got {} bytes, scale {:?})",
            bytes.len(),
            scale
        )));
    }
    // Float32 rows carry exactly `dim × 4` bytes; any other length cannot be
    // read as `dim` floats and is rejected like a missing column.
    if kind == VectorKind::Float32 && bytes.len() != dim as usize * 4 {
        return Err(SynapseKitError::DecodingFailure(format!(
            "float32 row must carry {dim} × 4 bytes (got {})",
            bytes.len()
        )));
    }
    if kind == VectorKind::Container && (dim == 0 || bytes.len() != dim as usize * 4 || scale.is_some()) {
        return Err(SynapseKitError::DecodingFailure("malformed container float payload".into()));
    }
    Ok(VectorPayload { kind, dim, bytes, scale })
}
