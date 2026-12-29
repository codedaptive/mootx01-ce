use genius_locus_kit::estate_format::EstateFormatVersion;
use genius_locus_kit::{EstateManifestEncryption, EstateRecord};
use persistence_kit::estate_migration::{detect_estate_file_state, EstateFileState};

use super::{manifest_refresh, replace_stale_plaintext_declaration, StalePlaintextDeclarationError, OFF_DECLARATION_LINE};

pub(super) fn default_estate_posture(
    active: &EstateRecord,
    format: EstateFormatVersion,
    resolve_backup: impl FnOnce() -> Result<persistence_kit::InstallKeyBackup, String>,
    now_ms: i64,
) -> Result<Option<String>, String> {
    if !matches!(
        detect_estate_file_state(&active.database_path()),
        EstateFileState::Absent | EstateFileState::Empty
    ) {
        return Ok(None);
    }
    match manifest_refresh::declared_encryption(active).map_err(|e| format!("mootx01: {e}"))? {
        Some(EstateManifestEncryption::Plaintext) => {
            match replace_stale_plaintext_declaration(active, format, resolve_backup, now_ms) {
                Ok(()) => Ok(Some("Estate encryption: a stale plaintext declaration was replaced; the new estate will be created ENCRYPTED (the default).".into())),
                Err(e @ StalePlaintextDeclarationError::InsideInstallTree(_)) => Err(format!("mootx01: {e}")),
                Err(StalePlaintextDeclarationError::PostureRefused(mismatch)) => {
                    Err(crate::commands::requested_posture::refusal_line("install", &mismatch))
                }
                Err(e) => Err(format!(
                    "mootx01: could not replace a stale plaintext declaration in {}: {e}{}",
                    active.manifest_path().display(),
                    e.recovery_guidance()
                )),
            }
        }
        Some(EstateManifestEncryption::Off) => Ok(Some(OFF_DECLARATION_LINE.into())),
        Some(EstateManifestEncryption::Encrypted) | None => Ok(None),
    }
}
