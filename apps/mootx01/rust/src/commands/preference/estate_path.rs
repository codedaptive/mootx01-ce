use genius_locus_kit::{EstateOpenPosture, EstateOpenPostureKind, EstateRecordKind};

use super::ProvisionedEstate;
use crate::commands::requested_posture::refusal_line;
use crate::commands::unencrypted_creation::UnencryptedCreation;
use crate::commands::wall_now_millis::wall_now_millis;

pub(crate) fn estate_path(command: &str, db: Option<&str>) -> Result<ProvisionedEstate, String> {
    let catalog = crate::core::estate_open::catalog(db)?;
    let record = catalog.active();
    persistence_kit::check_pre_encryption_orphan(&record.database_path()).map_err(|e| e.to_string())?;
    let was_missing = !record.database_path().exists();
    let (posture, _config, _key_origin, declaration) = EstateOpenPosture::resolve_with_key_origin(record)
        .map_err(|e| e.to_string())?;
    declaration.map_or(Ok(()), |declared| EstateOpenPosture::require_requested_posture(record, declared))
        .map_err(|mismatch| refusal_line(command, &mismatch))?;
    let plaintext = posture.is_plaintext();
    provision_if_missing(record, plaintext, wall_now_millis(), || {
        persistence_kit::InstallKeyBackup::platform_default().map_err(|e| e.to_string())
    })?;
    let created_unencrypted = match posture.kind {
        _ if !was_missing || record.kind != EstateRecordKind::Registered => None,
        EstateOpenPostureKind::Off => Some(UnencryptedCreation::Off),
        _ if plaintext => Some(UnencryptedCreation::Plaintext),
        _ => None,
    };
    Ok(ProvisionedEstate {
        path: record.database_path(), directory: record.directory.clone(),
        name: record.name.clone(), created_unencrypted,
    })
}

/// Provisions `record`'s database when it is missing, and does nothing when it
/// exists. `platform_backup` is called only for an encrypted estate, and before
/// the estate directory is made, so a location that cannot be resolved refuses
/// the encrypted estate and creates no estate directory. A plaintext estate
/// never calls it.
pub(super) fn provision_if_missing(
    record: &genius_locus_kit::EstateRecord,
    plaintext: bool,
    now_millis: i64,
    platform_backup: impl FnOnce() -> Result<persistence_kit::InstallKeyBackup, String>,
) -> Result<(), String> {
    if record.database_path().exists() {
        return Ok(());
    }
    let backup = if plaintext { None } else { Some(platform_backup()?) };
    crate::commands::db::provision_database(record, now_millis, backup.as_ref())
}
