// decode_reference.rs: the reference row decoder shared by the reference reads.

use super::{decode_reference_ext, decode_updated_at_millis, PersistedCountsReference};
use persistence_kit::{StorageRow, TypedValue};

pub(super) fn decode_reference(row: &StorageRow) -> Option<PersistedCountsReference> {
    let (is_subsumed, growth_term_digests) = match row.get("ext") {
        Some(TypedValue::Json(bytes)) | Some(TypedValue::Blob(bytes)) => {
            decode_reference_ext(bytes)
        }
        _ => (false, Vec::new()),
    };
    Some(PersistedCountsReference {
        model_id: match row.get("model_id") {
            Some(TypedValue::Text(value)) => value.clone(),
            _ => return None,
        },
        model_version: match row.get("model_version") {
            Some(TypedValue::Text(value)) => value.clone(),
            _ => return None,
        },
        content_id: match row.get("content_id") {
            Some(TypedValue::Text(value)) => value.clone(),
            _ => return None,
        },
        revision: match row.get("revision") {
            Some(TypedValue::Int(value)) => *value,
            _ => return None,
        },
        digest: match row.get("digest") {
            Some(TypedValue::Text(value)) => value.clone(),
            _ => return None,
        },
        updated_at_millis: decode_updated_at_millis(row.get("updated_at"))?,
        flags: if is_subsumed {
            PersistedCountsReference::FLAG_SUBSUMED
        } else {
            0
        },
        growth_term_digests,
    })
}
