// stored_chunk_id.rs: `stored_chunk_id`, the strict chunk id decoder.

use crate::error::{CorpusKitError, CorpusKitResult};
use persistence_kit::{StorageRow, TypedValue};
use uuid::Uuid;

pub(super) fn stored_chunk_id(row: &StorageRow) -> CorpusKitResult<Uuid> {
    match row.get("id") {
        Some(TypedValue::Uuid(id)) => Ok(*id),
        Some(TypedValue::Text(id)) => Uuid::parse_str(id)
            .map_err(|e| CorpusKitError::DecodingFailure(format!("chunks: invalid id: {e}"))),
        _ => Err(CorpusKitError::DecodingFailure("chunks: unreadable id".into())),
    }
}
