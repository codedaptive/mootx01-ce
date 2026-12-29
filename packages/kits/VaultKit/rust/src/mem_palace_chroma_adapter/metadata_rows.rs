use std::collections::HashMap;

use rusqlite::Connection;

use super::mem_palace_import_budget::MemPalaceImportBudget;
use super::text_bytes::text_bytes;
use crate::error::VaultKitError;

/// The rows `metadata_rows` returns: one `(embedding_id, metadata)` pair per
/// embedding, in embedding-rowid order.
type MetadataRows = Vec<(String, HashMap<String, String>)>;

/// All metadata rows of one segment, grouped per embedding:
/// `(embedding_id, {key: text_value})` in embedding-rowid order.
///
/// The value is COALESCEd across the four typed columns with the numeric
/// ones CAST to text by SQLite itself — the cross-port determinism anchor
/// (see the module header).
pub(crate) fn metadata_rows(
    db: &Connection,
    segment_id: &str,
    budget: &mut MemPalaceImportBudget,
) -> Result<MetadataRows, VaultKitError> {
    let mut stmt = db
        .prepare(
            "SELECT e.embedding_id, m.key, \
                    COALESCE(m.string_value, \
                             CAST(m.int_value AS TEXT), \
                             CAST(m.float_value AS TEXT), \
                             CAST(m.bool_value AS TEXT)) \
             FROM embeddings e \
             JOIN embedding_metadata m ON m.id = e.id \
             WHERE e.segment_id = ?1 \
             ORDER BY e.id, m.key",
        )
        .map_err(|e| budget.map_sql_error("prepare metadata scan", e))?;
    let mut rows = stmt
        .query([segment_id])
        .map_err(|e| budget.map_sql_error("query metadata scan", e))?;

    let mut out: Vec<(String, HashMap<String, String>)> = Vec::new();
    let mut current_id: Option<String> = None;
    let mut current_meta: HashMap<String, String> = HashMap::new();
    while let Some(row) = rows
        .next()
        .map_err(|e| budget.map_sql_error("read metadata row", e))?
    {
        let id: String = row
            .get(0)
            .map_err(|e| budget.map_sql_error("decode embedding id", e))?;
        let key: String = row
            .get(1)
            .map_err(|e| budget.map_sql_error("decode metadata key", e))?;
        let value: Option<String> = row
            .get(2)
            .map_err(|e| budget.map_sql_error("decode metadata value", e))?;
        budget.charge_row(id.len() + key.len() + text_bytes(value.as_ref()))?;
        if current_id.as_deref() != Some(id.as_str()) {
            if let Some(finished) = current_id.take() {
                out.push((finished, std::mem::take(&mut current_meta)));
            }
            current_id = Some(id);
        }
        // A row whose four value columns are all NULL has no value to
        // carry; the key is skipped (ChromaDB never writes such rows).
        if let Some(value) = value {
            current_meta.insert(key, value);
        }
    }
    if let Some(finished) = current_id {
        out.push((finished, current_meta));
    }
    Ok(out)
}
