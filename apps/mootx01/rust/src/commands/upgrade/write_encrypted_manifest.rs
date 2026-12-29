use super::{manifest_refresh, EstateManifestEncryption, EstateRecord};

pub(super) fn write_encrypted_manifest(
    record: &EstateRecord,
    encryption: EstateManifestEncryption,
    declaration: Option<EstateManifestEncryption>,
    now_millis: i64,
) -> Result<manifest_refresh::ManifestRefreshOutcome, manifest_refresh::ManifestRefreshError> {
    manifest_refresh::refresh_current_manifest(record, None, encryption, declaration, now_millis)
}
