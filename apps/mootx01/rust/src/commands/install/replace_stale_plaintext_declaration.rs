use genius_locus_kit::{EstateCatalog, EstateDeclarationClearError, EstateOpenPosture, EstateRecord};
use genius_locus_kit_migrations as manifest_refresh;

use super::{replace_stale_plaintext_declaration_with_refresh, StalePlaintextDeclarationError};

pub(super) fn replace_stale_plaintext_declaration(
    record: &EstateRecord,
    _format: genius_locus_kit::estate_format::EstateFormatVersion,
    resolve_backup: impl FnOnce() -> Result<persistence_kit::InstallKeyBackup, String>,
    now_millis: i64,
) -> Result<(), StalePlaintextDeclarationError> {
    let clear = |record: &EstateRecord| {
        let catalog = EstateCatalog::load()
            .map_err(|e| StalePlaintextDeclarationError::ManifestWriteFailedWithoutKey(e.to_string()))?;
        EstateOpenPosture::clear_plaintext_declaration(&catalog, record).map_err(|error| match error {
            EstateDeclarationClearError::Catalog(cause) => {
                StalePlaintextDeclarationError::ManifestWriteFailedWithoutKey(cause.to_string())
            }
            EstateDeclarationClearError::Contradicted(mismatch) => StalePlaintextDeclarationError::PostureRefused(mismatch),
        })
    };
    replace_stale_plaintext_declaration_with_refresh(record, clear, resolve_backup, || {
        let declared = manifest_refresh::declared_encryption(record).map_err(|e| e.to_string())?;
        manifest_refresh::refresh_current_manifest(
            record,
            None,
            genius_locus_kit::EstateManifestEncryption::Encrypted,
            declared,
            now_millis,
        )
        .map(|_| ())
        .map_err(|e| e.to_string())
    })
}
