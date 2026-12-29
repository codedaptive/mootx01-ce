//! `migrate_derivation_quality_rank`: applies the derivation ladder and stamps 1.16.

use std::sync::Arc;
use genius_locus_kit::{
    derivations::DerivationStore,
    estate_format::{EstateFormatStore, EstateFormatVersion},
    hydration::composite_schema,
};
use persistence_kit::Storage;
use crate::require_schema_upgrade_admission;
use persistence_kit_schema_migrations::{SchemaMigrationError, SchemaUpgradeAdmission};

use super::DerivationQualityRankMigrationError;

fn failure(e: impl std::fmt::Display) -> DerivationQualityRankMigrationError {
    DerivationQualityRankMigrationError::Storage(e.to_string())
}

pub fn migrate_derivation_quality_rank(storage: Arc<dyn Storage>, admission: Option<&SchemaUpgradeAdmission>, now_millis: i64)
    -> Result<(), DerivationQualityRankMigrationError> {
    require_schema_upgrade_admission(admission)?;
    let format = EstateFormatStore::new(Arc::clone(&storage));
    match format.read_if_present().map_err(failure)? {
        Some(EstateFormatVersion::V1_16) => return Ok(()),
        Some(EstateFormatVersion::V1_15) => {},
        other => return Err(DerivationQualityRankMigrationError::UnsupportedFormat(other)),
    }
    persistence_kit_schema_migrations::migrate_schema(
        &*storage,
        &DerivationStore::schema_declaration(),
        admission,
    )
        .map_err(|error| match error {
            SchemaMigrationError::NotAdmitted(error) => DerivationQualityRankMigrationError::NotAdmitted(error),
            SchemaMigrationError::Storage(error) => failure(error),
        })?;
    persistence_kit_schema_migrations::migrate_schema(&*storage, &composite_schema(), admission)
        .map_err(|error| match error {
            SchemaMigrationError::NotAdmitted(error) => DerivationQualityRankMigrationError::NotAdmitted(error),
            SchemaMigrationError::Storage(error) => failure(error),
        })?;
    format.stamp(EstateFormatVersion::V1_16, now_millis).map_err(failure)
}
