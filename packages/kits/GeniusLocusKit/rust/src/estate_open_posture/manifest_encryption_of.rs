use crate::estate_catalog::EstateCatalog;
use crate::estate_catalog::EstateManifestEncryption;
use crate::estate_catalog::EstateRecord;
use super::EstateOpenPosture;
use super::EstateOpenPostureError;

impl EstateOpenPosture {
    pub fn manifest_encryption_of(record: &EstateRecord) -> Result<Option<EstateManifestEncryption>, EstateOpenPostureError> {
        let outcome = if record.manifest_path().exists() && !EstateCatalog::manifest_is_empty(record) {
            EstateCatalog::read_manifest(record).map(|m| Some(m.encryption))
        } else {
            EstateCatalog::verify_files_stay_inside(record).map(|()| None)
        };
        outcome.map_err(EstateOpenPostureError::ManifestRefused)
    }
}
