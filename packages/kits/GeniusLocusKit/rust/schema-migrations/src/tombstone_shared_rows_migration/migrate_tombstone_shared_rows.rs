//! `migrate_tombstone_shared_rows`: marks every unmarked tombstone with bit 16 and stamps 1.18.

use std::sync::Arc;

use corpus_kit::index_state_store::CorpusIndexStateStore;
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use persistence_kit::Storage;
use crate::migrate_unrecorded_schema::migrate_unrecorded_schema;
use crate::require_schema_upgrade_admission;
use persistence_kit_schema_migrations::{SchemaMigrationError, SchemaUpgradeAdmission};

use super::{TombstoneSharedRowsMigrationError, TombstoneSharedRowsMigrationReport};

fn failure(e: impl std::fmt::Display) -> TombstoneSharedRowsMigrationError {
    TombstoneSharedRowsMigrationError::Storage(e.to_string())
}

pub fn migrate_tombstone_shared_rows(storage: Arc<dyn Storage>, admission: Option<&SchemaUpgradeAdmission>, now_millis: i64)
    -> Result<TombstoneSharedRowsMigrationReport, TombstoneSharedRowsMigrationError> {
    require_schema_upgrade_admission(admission)?;
    let format = EstateFormatStore::new(Arc::clone(&storage));
    match format.read_if_present().map_err(failure)? {
        Some(EstateFormatVersion::V1_18) => return Ok(TombstoneSharedRowsMigrationReport::default()),
        Some(EstateFormatVersion::V1_17) => {}
        other => return Err(TombstoneSharedRowsMigrationError::UnsupportedFormat(other)),
    }
    migrate_unrecorded_schema(storage.as_ref(), &CorpusIndexStateStore::schema_declaration(), 4, admission)
        .map_err(|error| match error {
            SchemaMigrationError::NotAdmitted(error) => TombstoneSharedRowsMigrationError::NotAdmitted(error),
            SchemaMigrationError::Storage(error) => failure(error),
        })?;
    let index_state = CorpusIndexStateStore::new(Arc::clone(&storage));
    let mut report = TombstoneSharedRowsMigrationReport::default();
    for state in index_state.all_states().map_err(failure)? {
        if state.is_removed() && !state.is_shared_rows_retained() {
            index_state.soft_remove(&state.content_id, now_millis, true).map_err(failure)?;
            report.marked += 1;
        }
    }
    format.stamp(EstateFormatVersion::V1_18, now_millis).map_err(failure)?;
    Ok(report)
}
