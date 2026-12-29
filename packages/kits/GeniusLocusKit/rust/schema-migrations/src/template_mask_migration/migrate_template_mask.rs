use crate::record_historical_composite::record_historical_composite;
use std::sync::Arc;
use genius_locus_kit::{
    estate_format::{EstateFormatStore, EstateFormatVersion},
    hydration::pre_quality_rank_composite_schema,
};
use locus_kit_schema_migrations::{upgrade_locus_kit_schema, LocusKitSchemaUpgradeError};
use persistence_kit::Storage;
use crate::require_schema_upgrade_admission;
use persistence_kit_schema_migrations::{SchemaMigrationError, SchemaUpgradeAdmission};

use super::TemplateMaskMigrationError;

fn failure(e: impl std::fmt::Display) -> TemplateMaskMigrationError { TemplateMaskMigrationError::Storage(e.to_string()) }

/// Migrates a 1.14 estate to 1.15: climbs LocusKit to schema 22, records the frozen 1.15 composite
/// and stamps 1.15 last. A current stamp is a no-op; any other stamp, or a LocusKit schema below 21,
/// is `UnsupportedFormat`.
pub fn migrate_template_mask(storage: Arc<dyn Storage>, admission: Option<&SchemaUpgradeAdmission>, now_millis: i64)
    -> Result<(), TemplateMaskMigrationError> {
    require_schema_upgrade_admission(admission)?;
    let format = EstateFormatStore::new(Arc::clone(&storage));
    let found = format.read_if_present().map_err(failure)?;
    match found {
        Some(EstateFormatVersion::V1_15) => return Ok(()),
        Some(EstateFormatVersion::V1_14) => {},
        other => return Err(TemplateMaskMigrationError::UnsupportedFormat(other)),
    }
    // Format 1.14 carries LocusKit schema 21 and format 1.15 carries 22.
    if storage.current_schema_version_for(locus_kit::schema::KIT_ID).map_err(failure)? < 21 {
        return Err(TemplateMaskMigrationError::UnsupportedFormat(found));
    }
    // Only the identity backfill of a schema 10 store consults the resolver, and the check above refuses one.
    upgrade_locus_kit_schema(&*storage, admission, &|_: &str| Default::default(), 22)
        .map_err(|error| match error {
            LocusKitSchemaUpgradeError::NotAdmitted(error) => TemplateMaskMigrationError::NotAdmitted(error),
            LocusKitSchemaUpgradeError::LocusKit(error) => failure(error),
        })?;
    record_historical_composite(storage.as_ref(), pre_quality_rank_composite_schema(), admission)
        .map_err(|error| match error {
            SchemaMigrationError::NotAdmitted(error) => TemplateMaskMigrationError::NotAdmitted(error),
            SchemaMigrationError::Storage(error) => failure(error),
        })?;
    format.stamp(EstateFormatVersion::V1_15, now_millis).map_err(failure)
}
