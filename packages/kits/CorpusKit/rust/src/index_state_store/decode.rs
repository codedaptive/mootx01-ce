// decode.rs: `CorpusIndexStateStore::decode`, one stored row to a `CorpusIndexState`.

use super::CorpusIndexStateStore;
use super::CorpusIndexState;
use persistence_kit::{StorageRow, TypedValue};

impl CorpusIndexStateStore {
    // MARK: - Decoding

    pub(super) fn decode(content_id: &str, row: &StorageRow) -> Option<CorpusIndexState> {
        let (
            Some(TypedValue::Int(revision)),
            Some(TypedValue::Text(digest)),
            Some(TypedValue::Int(index_version)),
        ) = (
            row.get("revision"),
            row.get("digest"),
            row.get("index_version"),
        )
        else {
            return None;
        };
        let applied_cursor = match row.get("applied_cursor") {
            Some(TypedValue::Text(c)) => Some(c.clone()),
            _ => None,
        };
        // Both Rust backends return TIMESTAMP as Timestamp(millis).
        let updated_at_millis = match row.get("updated_at") {
            Some(TypedValue::Timestamp(millis)) => *millis,
            _ => return None,
        };
        // Decode operational_bitmap; tolerate Int (InMemory DEFAULT path) and
        // Bitmap (SQLite) variants — both carry an i64 payload.
        let operational_bitmap = match row.get("operational_bitmap") {
            Some(TypedValue::Bitmap(bm)) => *bm,
            Some(TypedValue::Int(bm)) => *bm,
            _ => 0,
        };
        Some(CorpusIndexState {
            content_id: content_id.to_string(),
            revision: *revision,
            digest: digest.clone(),
            index_version: *index_version,
            applied_cursor,
            updated_at_millis,
            operational_bitmap,
        })
    }
}
