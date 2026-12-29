use super::*;

pub(super) fn encryption_offer_applies(
    record: &EstateRecord,
    state: persistence_kit::estate_migration::EstateFileState,
) -> bool {
    state == persistence_kit::estate_migration::EstateFileState::Plaintext
        && !matches!(
            manifest_refresh::declared_encryption(record),
            Ok(Some(EstateManifestEncryption::Off)) | Err(_)
        )
}
