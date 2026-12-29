use std::path::Path;

use super::kg_entity_note::kg_entity_note;
use super::kg_triple_note::kg_triple_note;
use super::kg_triple_row::KgTripleRow;
use super::mem_palace_import_budget::MemPalaceImportBudget;
use super::open_read_only;
use super::text_bytes::text_bytes;
use crate::error::VaultKitError;
use crate::note_ir::NoteIR;

// MARK: - Store 3: knowledge_graph.sqlite3

/// Read the KG file into one note per entity and one per triple. A
/// missing file is an empty KG (a palace whose KG was never built).
///
/// The file's size on disk is NOT charged: only the column text this
/// adapter actually materializes is, row by row. A large SQLite file whose
/// rows are never read costs no memory.
///
/// A NULL entity or triple id is read as "" and the row is still mapped.
/// The import refuses a KG note whose stable_source_key is empty and counts
/// it in items_skipped (`VaultBridge::import_notes`).
pub(super) fn knowledge_graph_notes(
    db_path: &Path,
    budget: &mut MemPalaceImportBudget,
) -> Result<Vec<NoteIR>, VaultKitError> {
    if !db_path.exists() {
        return Ok(Vec::new());
    }
    let db = open_read_only(db_path, budget)?;
    let mut notes = Vec::new();

    {
        let mut stmt = db
            .prepare("SELECT id, name, type, properties, created_at FROM entities ORDER BY id")
            .map_err(|e| budget.map_sql_error("prepare entities scan", e))?;
        let mut rows = stmt
            .query([])
            .map_err(|e| budget.map_sql_error("query entities", e))?;
        while let Some(row) = rows
            .next()
            .map_err(|e| budget.map_sql_error("read entity row", e))?
        {
            let id: String = row
                .get::<_, Option<String>>(0)
                .map_err(|e| budget.map_sql_error("decode entity id", e))?
                .unwrap_or_default();
            let name: Option<String> = row
                .get(1)
                .map_err(|e| budget.map_sql_error("decode entity name", e))?;
            let type_: Option<String> = row
                .get(2)
                .map_err(|e| budget.map_sql_error("decode entity type", e))?;
            let properties: Option<String> = row
                .get(3)
                .map_err(|e| budget.map_sql_error("decode entity properties", e))?;
            let created_at: Option<String> = row
                .get(4)
                .map_err(|e| budget.map_sql_error("decode entity created_at", e))?;
            budget.charge_row(
                id.len()
                    + text_bytes(name.as_ref())
                    + text_bytes(type_.as_ref())
                    + text_bytes(properties.as_ref())
                    + text_bytes(created_at.as_ref()),
            )?;
            notes.push(kg_entity_note(
                &id,
                &name.unwrap_or_default(),
                type_.as_deref(),
                properties.as_deref(),
                created_at.as_deref(),
            ));
        }
    }

    {
        let mut stmt = db
            .prepare(
                "SELECT id, subject, predicate, object, valid_from, valid_to, \
                        CAST(confidence AS TEXT), source_closet, source_file, \
                        source_drawer_id, adapter_name, extracted_at \
                 FROM triples ORDER BY id",
            )
            .map_err(|e| budget.map_sql_error("prepare triples scan", e))?;
        let mut rows = stmt
            .query([])
            .map_err(|e| budget.map_sql_error("query triples", e))?;
        while let Some(row) = rows
            .next()
            .map_err(|e| budget.map_sql_error("read triple row", e))?
        {
            // The closure borrows `row` only; the budget is charged after
            // every column is decoded so it cannot be borrowed here too.
            let get = |i: usize| -> Result<Option<String>, VaultKitError> {
                row.get(i)
                    .map_err(|e| sql_err("decode triple column", e))
            };
            let id: String = row
                .get::<_, Option<String>>(0)
                .map_err(|e| sql_err("decode triple id", e))?
                .unwrap_or_default();
            let decoded = KgTripleRow {
                id,
                subject: get(1)?.unwrap_or_default(),
                predicate: get(2)?.unwrap_or_default(),
                object: get(3)?.unwrap_or_default(),
                valid_from: get(4)?,
                valid_to: get(5)?,
                confidence_text: get(6)?,
                source_closet: get(7)?,
                source_file: get(8)?,
                source_drawer_id: get(9)?,
                adapter_name: get(10)?,
                extracted_at: get(11)?,
            };
            budget.charge_row(decoded.text_bytes())?;
            notes.push(kg_triple_note(decoded));
        }
    }
    Ok(notes)
}

/// Map a rusqlite error into the adapter error case with context.
fn sql_err(context: &str, e: rusqlite::Error) -> VaultKitError {
    VaultKitError::AdapterError(format!("{context}: {e}"))
}
