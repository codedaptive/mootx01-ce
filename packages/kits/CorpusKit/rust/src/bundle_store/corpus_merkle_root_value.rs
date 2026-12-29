use crate::error::{CorpusKitError, CorpusKitResult};
use persistence_kit::{Column, RowStore, StoragePredicate, StorageRow, TypedValue};
use substrate_lib::merkle_hash;
use substrate_types::content_hash::ContentHash;
use uuid::Uuid;

/// A pre-v3 row with text but no hash is not scrubbed, nor is an empty chunk with a hash.
fn is_scrubbed(row: &StorageRow) -> bool {
    matches!(row.get("text"), Some(TypedValue::Text(t)) if t.is_empty())
        && matches!(row.get("content_hash"), None | Some(TypedValue::Null))
}

/// Compute the root without writing. Scrubbed chunks have no leaves, so a
/// source with no live chunks has a NULL root.
pub(crate) fn corpus_merkle_root_value(source_id: &str, rows: &dyn RowStore) -> CorpusKitResult<TypedValue> {
    let predicate = StoragePredicate::Eq(
        Column::new("chunks", "source_id"),
        TypedValue::Text(source_id.to_string()),
    );
    let chunk_rows = rows
        .query("chunks", Some(&predicate), &[], None, None)
        .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;

    let mut child_hashes: Vec<([u8; 16], ContentHash)> = Vec::new();
    for row in chunk_rows.iter().filter(|row| !is_scrubbed(row)) {
        let chunk_id = match row.get("id") {
            Some(TypedValue::Uuid(u)) => *u,
            Some(TypedValue::Text(s)) => match Uuid::parse_str(s) {
                Ok(u) => u,
                Err(_) => continue,
            },
            _ => continue,
        };

        let content_hash = match row.get("content_hash") {
            Some(TypedValue::Blob(data)) if data.len() == 32 => {
                let mut bytes = [0u8; 32];
                bytes.copy_from_slice(data);
                ContentHash::new(bytes)
            }
            _ => {
                // Pre-v3 chunks need a leaf hash computed from their text.
                let text = match row.get("text") {
                    Some(TypedValue::Text(t)) => t.as_bytes().to_vec(),
                    _ => Vec::new(),
                };
                merkle_hash::leaf(chunk_id.as_bytes(), &text, &[])
            }
        };
        child_hashes.push((*chunk_id.as_bytes(), content_hash));
    }

    Ok(if child_hashes.is_empty() {
        TypedValue::Null
    } else {
        TypedValue::Blob(merkle_hash::interior(&child_hashes).bytes().to_vec())
    })
}
