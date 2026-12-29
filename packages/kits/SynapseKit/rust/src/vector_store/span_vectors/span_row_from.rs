//! `span_row_from` / `span_row_index`: decode a `vectors` row as a span row.

use super::*;

/// Decode one `vectors` row into a span row; `None` when malformed.
pub(super) fn span_row_from(row: &persistence_kit::StorageRow) -> Option<SpanVectorRow> {
    let index = match row.get("vector_index") {
        Some(TypedValue::Int(v)) if *v >= 0 && *v <= u32::MAX as i64 => *v as u32,
        _ => return None,
    };
    let dim = match row.get("dim") {
        Some(TypedValue::Int(v)) if *v > 0 => *v as usize,
        _ => return None,
    };
    let bytes = match row.get("payload") {
        Some(TypedValue::Blob(b)) if b.len() == dim => b,
        _ => return None,
    };
    let scale = match row.get("scale") {
        Some(TypedValue::Float(f)) => *f as f32,
        _ => return None,
    };
    let ext = match row.get("ext") {
        Some(TypedValue::Text(s)) => s,
        _ => return None,
    };
    let (start_word, end_word, content_version) = decode_span_ext(ext)?;
    Some(SpanVectorRow {
        index,
        int8: bytes.iter().map(|&b| b as i8).collect(),
        scale,
        start_word,
        end_word,
        content_version,
    })
}

pub(super) fn span_row_index(row: &persistence_kit::StorageRow) -> Option<u32> {
    match row.get("vector_index") {
        Some(TypedValue::Int(value)) if *value >= 0 && *value <= u32::MAX as i64 => Some(*value as u32),
        _ => None,
    }
}
