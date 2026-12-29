// EstateOpenPosture::resolve for a catalog record, and the record form's backup seam.

use persistence_kit::EstateEncryptionConfig;
use persistence_kit::InstallKeyBackup;

use crate::estate_catalog::EstateBackend;
use crate::estate_catalog::EstateManifestEncryption;
use crate::estate_catalog::EstateRecord;
use crate::estate_catalog::EstateRecordKind;
use super::EstateOpenPosture;
use super::EstateOpenPostureError;
use super::EstateOpenPostureKeyOrigin;
#[cfg(test)]
use super::RECORD_FORM_BACKUP;

impl EstateOpenPosture {
    pub fn resolve(record: &EstateRecord) -> Result<(Self, EstateEncryptionConfig, Option<EstateManifestEncryption>), EstateOpenPostureError> {
        Self::resolve_with_key_origin(record).map(|(posture, config, _, declaration)| (posture, config, declaration))
    }

    pub fn resolve_with_key_origin(record: &EstateRecord) -> Result<(Self, EstateEncryptionConfig, Option<EstateOpenPostureKeyOrigin>, Option<EstateManifestEncryption>), EstateOpenPostureError> {
        if let EstateBackend::Postgresql { .. } = record.backend {
            return Err(EstateOpenPostureError::BackendHasNoDatabaseFile {
                name: record.name.clone(),
                backend: record.backend.kind_name().to_string(),
            });
        }
        let manifest = Self::manifest_encryption_of(record)?;
        let backup = Self::record_form_backup();
        let database = record.database_path();
        Self::refuse_unopenable_file(&database)?;
        Self::resolve_declared_file(&database, record.kind == EstateRecordKind::Registered, manifest, false, backup.as_ref())
            .map(|(posture, config, origin)| (posture, config, origin, manifest))
    }

    /// The backup location the record form passes on. `None` in every
    /// shipping build, so `resolve_declared_file` uses
    /// `InstallKeyBackup::platform_default()`. A unit test may set a scratch
    /// folder for its own thread (`RECORD_FORM_BACKUP`), so a record-form test
    /// never reads or writes the real `$HOME/.mootx01-key-backup`
    /// (EstateEncryption Caller duty 5).
    fn record_form_backup() -> Option<InstallKeyBackup> {
        #[cfg(test)]
        {
            RECORD_FORM_BACKUP.with(|backup| backup.borrow().clone())
        }
        #[cfg(not(test))]
        {
            None
        }
    }
}
