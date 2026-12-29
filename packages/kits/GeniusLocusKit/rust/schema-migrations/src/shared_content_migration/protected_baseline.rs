// The protected-state folds captured before the migration and refolded at verification.

use persistence_kit::{Storage, TypedValue};
use persistence_kit_schema_migrations::{SchemaMigrationError, SchemaUpgradeAdmission};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use synapsekit::VectorStore;

use super::storage_failure::storage_failure;
use super::{SharedContentMigrationError, SharedContentMigrationState};

pub(super) fn protected_baseline(
    storage: &Arc<dyn Storage>,
    admission: Option<&SchemaUpgradeAdmission>,
    legacy_vector_keys: &BTreeSet<String>,
) -> Result<BTreeMap<String, String>, SharedContentMigrationError> {
    let mut baseline: BTreeMap<String, String> = BTreeMap::new();
    let inventory =
        persistence_kit::capture_inventory(storage, &["drawers", "associations"], &BTreeMap::new())
            .map_err(|e| {
                storage_failure(SharedContentMigrationState::LegacyInventoryCaptured, e)
            })?;
    for entry in inventory {
        baseline.insert(entry.table, entry.content_fold);
    }
    baseline.insert(
        "vectors:protected".to_string(),
        protected_vectors_fold(storage, admission, legacy_vector_keys)?,
    );
    Ok(baseline)
}

pub(super) fn protected_vectors_fold(
    storage: &Arc<dyn Storage>,
    admission: Option<&SchemaUpgradeAdmission>,
    excluded_keys: &BTreeSet<String>,
) -> Result<String, SharedContentMigrationError> {
    persistence_kit_schema_migrations::migrate_schema(
        storage.as_ref(),
        &VectorStore::schema_declaration(),
        admission,
    )
    .map_err(|error| match error {
        SchemaMigrationError::NotAdmitted(error) => SharedContentMigrationError::NotAdmitted(error),
        SchemaMigrationError::Storage(error) => storage_failure(SharedContentMigrationState::LegacyInventoryCaptured, error),
    })?;
    let rows = storage
        .row_store()
        .query("vectors", None, &[], None, None)
        .map_err(|e| storage_failure(SharedContentMigrationState::LegacyInventoryCaptured, e))?;
    let mut combined: u64 = 0;
    let excluded_cols: BTreeSet<String> = ["id"].iter().map(|s| s.to_string()).collect();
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
        let key = format!("{item_id}|{vector_index}|{model_id}");
        if excluded_keys.contains(&key) {
            continue;
        }
        let encoded =
            persistence_kit::database_inventory::canonical_row_encoding(row, &excluded_cols);
        let hash = persistence_kit::layout_signature::fnv1a64_fold(
            encoded.as_bytes(),
            persistence_kit::layout_signature::FNV1A64_OFFSET_BASIS,
        );
        combined = combined.wrapping_add(hash);
    }
    Ok(format!("{combined:016x}"))
}
