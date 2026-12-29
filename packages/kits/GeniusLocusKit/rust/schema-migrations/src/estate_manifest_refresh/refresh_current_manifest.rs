use genius_locus_kit::estate_catalog::{EstateManifestEncryption, EstateRecord};
use genius_locus_kit::estate_format::EstateFormatVersion;
use genius_locus_kit::EstateOpenPosture;
use crate::require_schema_upgrade_admission;
use persistence_kit_schema_migrations::SchemaUpgradeAdmission;

use super::{refresh, ManifestRefreshError, ManifestRefreshOutcome};

/// Check admission and posture before accessing the manifest. Distinguish a write
/// from an exact match or pending encryption without a declaration.
pub fn refresh_current_manifest(
    estate: &EstateRecord,
    admission: Option<&SchemaUpgradeAdmission>,
    encryption: EstateManifestEncryption,
    declaration: Option<EstateManifestEncryption>,
    now_millis: i64,
) -> Result<ManifestRefreshOutcome, ManifestRefreshError> {
    if admission.is_some() {
        require_schema_upgrade_admission(admission).map_err(ManifestRefreshError::NotAdmitted)?;
    }
    let Some(posture) = EstateOpenPosture::refresh_encryption(estate, encryption, declaration)
        .map_err(ManifestRefreshError::PostureMismatch)? else {
        return Ok(ManifestRefreshOutcome::Pending);
    };
    match refresh(estate, EstateFormatVersion::CURRENT, posture, now_millis) {
        Ok(true) => Ok(ManifestRefreshOutcome::Written),
        Ok(false) => Ok(ManifestRefreshOutcome::AlreadyMatched),
        Err(error) => Err(ManifestRefreshError::Catalog(error)),
    }
}
