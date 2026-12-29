use crate::record_historical_composite::record_historical_composite;
use std::sync::Arc;
use corpus_kit_providers::wing_lexicon_store::WingLexiconStore;
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::hydration::pre_p11_composite_schema;
use persistence_kit::Storage;
use crate::require_schema_upgrade_admission;
use persistence_kit_schema_migrations::{SchemaMigrationError, SchemaUpgradeAdmission};

use super::WingLexiconMigrationError;

pub fn migrate_wing_lexicon(storage: Arc<dyn Storage>, admission: Option<&SchemaUpgradeAdmission>, now_millis: i64)
    -> Result<(), WingLexiconMigrationError> {
    require_schema_upgrade_admission(admission)?;
    let format = EstateFormatStore::new(Arc::clone(&storage));
    let found = format.read_if_present()
        .map_err(|error| WingLexiconMigrationError::Storage(format!("read format: {error}")))?;
    match found {
        Some(EstateFormatVersion::V1_12) => return Ok(()),
        Some(EstateFormatVersion::V1_11) => {},
        other => return Err(WingLexiconMigrationError::UnsupportedFormat(other)),
    }

    let payload = WingLexiconStore::payload_schema_declaration();
    persistence_kit_schema_migrations::migrate_schema(&*storage, &payload, admission)
        .map_err(|error| match error {
            SchemaMigrationError::NotAdmitted(error) => WingLexiconMigrationError::NotAdmitted(error),
            SchemaMigrationError::Storage(error) => WingLexiconMigrationError::Storage(format!("wing payload: {error}")),
        })?;
    record_historical_composite(storage.as_ref(), pre_p11_composite_schema(), admission)
        .map_err(|error| match error {
            SchemaMigrationError::NotAdmitted(error) => WingLexiconMigrationError::NotAdmitted(error),
            SchemaMigrationError::Storage(error) => WingLexiconMigrationError::Storage(format!("composite: {error}")),
        })?;
    let version = storage.current_schema_version_for(&payload.kit_id)
        .map_err(|error| WingLexiconMigrationError::Storage(format!("wing version: {error}")))?;
    if version < payload.version { return Err(WingLexiconMigrationError::IncompleteSchema); }
    storage.row_store().count("corpus_wing_lexicon_payload", None)
        .map_err(|error| WingLexiconMigrationError::Storage(format!("wing table: {error}")))?;
    format.stamp(EstateFormatVersion::V1_12, now_millis)
        .map_err(|error| WingLexiconMigrationError::Storage(format!("stamp: {error}")))
}
