// The legacy inventory readers: source ids, chunk ids and chunk-keyed vector keys.

use persistence_kit::{Storage, TypedValue};
use std::collections::BTreeSet;
use std::sync::Arc;

use super::storage_failure::storage_failure;
use super::{SharedContentMigrationError, SharedContentMigrationState};

pub(super) fn legacy_source_ids(
    storage: &Arc<dyn Storage>,
) -> Result<Vec<String>, SharedContentMigrationError> {
    let rows = storage
        .row_store()
        .query("chunks", None, &[], None, None)
        .map_err(|e| storage_failure(SharedContentMigrationState::CanonicalValidated, e))?;
    let mut out: BTreeSet<String> = BTreeSet::new();
    for row in &rows {
        if let Some(TypedValue::Text(source_id)) = row.get("source_id") {
            out.insert(source_id.clone());
        }
    }
    Ok(out.into_iter().collect())
}

pub(super) fn legacy_chunk_ids(
    storage: &Arc<dyn Storage>,
) -> Result<Vec<String>, SharedContentMigrationError> {
    let rows = storage
        .row_store()
        .query("chunks", None, &[], None, None)
        .map_err(|e| storage_failure(SharedContentMigrationState::LegacyInventoryCaptured, e))?;
    let mut out: Vec<String> = Vec::new();
    for row in &rows {
        match row.get("id") {
            Some(TypedValue::Uuid(id)) => out.push(id.to_string().to_uppercase()),
            Some(TypedValue::Text(id)) => out.push(id.to_uppercase()),
            _ => {}
        }
    }
    out.sort();
    Ok(out)
}

pub(super) fn legacy_vector_keys(
    storage: &Arc<dyn Storage>,
    chunk_ids: &BTreeSet<String>,
) -> Result<Vec<String>, SharedContentMigrationError> {
    let rows = storage
        .row_store()
        .query("vectors", None, &[], None, None)
        .map_err(|e| storage_failure(SharedContentMigrationState::LegacyInventoryCaptured, e))?;
    let mut out: Vec<String> = Vec::new();
    for row in &rows {
        let (
            Some(TypedValue::Text(item_id)),
            Some(TypedValue::Int(vector_index)),
            Some(TypedValue::Text(model_id)),
        ) = (
            row.get("item_id"),
            row.get("vector_index"),
            row.get("model_id"),
        )
        else {
            continue;
        };
        if chunk_ids.contains(&item_id.to_uppercase()) {
            out.push(format!("{item_id}|{vector_index}|{model_id}"));
        }
    }
    out.sort();
    Ok(out)
}
