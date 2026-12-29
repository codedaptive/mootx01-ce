use rusqlite::Connection;

use super::mem_palace_import_budget::MemPalaceImportBudget;
use crate::error::VaultKitError;

/// The METADATA segment id for a collection name, or `None` when the
/// collection does not exist in this file. ChromaDB stores per-row
/// metadata under the collection's metadata segment, so this id is the
/// join key for everything we read.
pub(crate) fn metadata_segment_id(
    db: &Connection,
    collection: &str,
    budget: &mut MemPalaceImportBudget,
) -> Result<Option<String>, VaultKitError> {
    let mut stmt = db
        .prepare(
            "SELECT s.id FROM segments s \
             JOIN collections c ON s.collection = c.id \
             WHERE c.name = ?1 AND s.scope = 'METADATA' \
             LIMIT 1",
        )
        .map_err(|e| budget.map_sql_error("prepare segment lookup", e))?;
    let mut rows = stmt
        .query([collection])
        .map_err(|e| budget.map_sql_error("query segment lookup", e))?;
    match rows
        .next()
        .map_err(|e| budget.map_sql_error("read segment lookup", e))?
    {
        Some(row) => {
            let id: String = row
                .get(0)
                .map_err(|e| budget.map_sql_error("decode segment id", e))?;
            budget.charge_row(id.len())?;
            Ok(Some(id))
        }
        None => Ok(None),
    }
}
