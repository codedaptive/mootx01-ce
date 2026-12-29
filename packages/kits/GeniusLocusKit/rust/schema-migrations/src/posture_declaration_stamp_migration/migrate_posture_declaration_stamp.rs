//! `migrate_posture_declaration_stamp`: stamps 1.19 on a 1.18 estate.

use std::sync::Arc;

use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use persistence_kit::Storage;
use crate::require_schema_upgrade_admission;
use persistence_kit_schema_migrations::SchemaUpgradeAdmission;

use super::{PostureDeclarationStampMigrationError, PostureDeclarationStampMigrationReport};

fn failure(e: impl std::fmt::Display) -> PostureDeclarationStampMigrationError {
    PostureDeclarationStampMigrationError::Storage(e.to_string())
}

pub fn migrate_posture_declaration_stamp(storage: Arc<dyn Storage>, admission: Option<&SchemaUpgradeAdmission>, now_millis: i64)
    -> Result<PostureDeclarationStampMigrationReport, PostureDeclarationStampMigrationError> {
    require_schema_upgrade_admission(admission)?;
    let format = EstateFormatStore::new(storage);
    match format.read_if_present().map_err(failure)? {
        Some(EstateFormatVersion::V1_19) => return Ok(PostureDeclarationStampMigrationReport::default()),
        Some(EstateFormatVersion::V1_18) => {}
        other => return Err(PostureDeclarationStampMigrationError::UnsupportedFormat(other)),
    }
    format.stamp(EstateFormatVersion::V1_19, now_millis).map_err(failure)?;
    Ok(PostureDeclarationStampMigrationReport { stamped: true })
}
