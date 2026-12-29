use genius_locus_kit::{EstateCatalog, EstateRecord};
use persistence_kit::estate_migration::{detect_estate_file_state, EstateFileState};

use super::StalePlaintextDeclarationError;

pub(super) fn replace_stale_plaintext_declaration_with_refresh(
    record: &EstateRecord,
    clear: impl FnOnce(&EstateRecord) -> Result<bool, StalePlaintextDeclarationError>,
    resolve_backup: impl FnOnce() -> Result<persistence_kit::InstallKeyBackup, String>,
    refresh: impl FnOnce() -> Result<(), String>,
) -> Result<(), StalePlaintextDeclarationError> {
    EstateCatalog::refuse_inside_install_tree(&record.directory).map_err(StalePlaintextDeclarationError::InsideInstallTree)?;
    if record.kind == genius_locus_kit::EstateRecordKind::Registered {
        clear(record)?;
        let declared = genius_locus_kit_migrations::declared_encryption(record)
            .map_err(|e| StalePlaintextDeclarationError::ManifestWriteFailedWithoutKey(e.to_string()))?;
        let backup = resolve_backup().map_err(StalePlaintextDeclarationError::KeyProvisionFailed)?;
        let provided = crate::commands::db::provide_install_key(&record.database_path(), declared, &backup)
            .map_err(|e| StalePlaintextDeclarationError::KeyProvisionFailed(e.to_string()))?;
        if let Some(notice) = crate::commands::db::key_restored_notice(provided.origin) {
            eprint!("{notice}");
        }
        if detect_estate_file_state(&record.database_path()) == EstateFileState::Plaintext {
            return Ok(());
        }
    }
    refresh().map_err(|error| {
        if record.kind == genius_locus_kit::EstateRecordKind::Registered {
            StalePlaintextDeclarationError::ManifestWriteFailedKeyKept(error)
        } else {
            StalePlaintextDeclarationError::ManifestWriteFailedWithoutKey(error)
        }
    })
}
