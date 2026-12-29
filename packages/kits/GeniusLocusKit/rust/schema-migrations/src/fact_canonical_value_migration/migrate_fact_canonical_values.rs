use crate::record_historical_composite::record_historical_composite;
use std::sync::Arc;

use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::hydration::pre_p14_composite_schema;
use locus_kit::fact_enumeration::FactCanonicalValueStore;
use persistence_kit::Storage;
use crate::require_schema_upgrade_admission;
use persistence_kit_schema_migrations::{SchemaMigrationError, SchemaUpgradeAdmission};

use super::FactCanonicalValueMigrationError;

pub fn migrate_fact_canonical_values(storage: Arc<dyn Storage>, admission: Option<&SchemaUpgradeAdmission>, now_millis: i64)
    -> Result<(), FactCanonicalValueMigrationError> {
    require_schema_upgrade_admission(admission)?;
    let format = EstateFormatStore::new(Arc::clone(&storage));
    let found = format.read_if_present()
        .map_err(|error| FactCanonicalValueMigrationError::Storage(format!("read format: {error}")))?;
    match found {
        Some(EstateFormatVersion::V1_13) => return Ok(()),
        Some(EstateFormatVersion::V1_12) => {},
        other => return Err(FactCanonicalValueMigrationError::UnsupportedFormat(other)),
    }

    let canonical = FactCanonicalValueStore::schema_declaration();
    persistence_kit_schema_migrations::migrate_schema(&*storage, &canonical, admission)
        .map_err(|error| match error {
            SchemaMigrationError::NotAdmitted(error) => FactCanonicalValueMigrationError::NotAdmitted(error),
            SchemaMigrationError::Storage(error) => FactCanonicalValueMigrationError::Storage(format!("canonical values: {error}")),
        })?;
    record_historical_composite(storage.as_ref(), pre_p14_composite_schema(), admission)
        .map_err(|error| match error {
            SchemaMigrationError::NotAdmitted(error) => FactCanonicalValueMigrationError::NotAdmitted(error),
            SchemaMigrationError::Storage(error) => FactCanonicalValueMigrationError::Storage(format!("composite: {error}")),
        })?;
    let version = storage.current_schema_version_for(&canonical.kit_id)
        .map_err(|error| FactCanonicalValueMigrationError::Storage(format!("canonical version: {error}")))?;
    if version < canonical.version { return Err(FactCanonicalValueMigrationError::IncompleteSchema); }
    storage.row_store().count("kg_fact_canonical_values", None)
        .map_err(|error| FactCanonicalValueMigrationError::Storage(format!("canonical table: {error}")))?;
    format.stamp(EstateFormatVersion::V1_13, now_millis)
        .map_err(|error| FactCanonicalValueMigrationError::Storage(format!("stamp: {error}")))
}
