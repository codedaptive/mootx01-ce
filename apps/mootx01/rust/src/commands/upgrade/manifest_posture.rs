use super::*;

pub(super) fn manifest_posture(
    state: persistence_kit::estate_migration::EstateFileState,
    declared: Option<EstateManifestEncryption>,
) -> EstateManifestEncryption {
    use persistence_kit::estate_migration::EstateFileState;
    match (state, declared) {
        (_, Some(EstateManifestEncryption::Off)) => EstateManifestEncryption::Off,
        (EstateFileState::Absent | EstateFileState::Empty, _) => declared.unwrap_or(EstateManifestEncryption::Encrypted),
        (EstateFileState::Ciphertext, _) => EstateManifestEncryption::Encrypted,
        (EstateFileState::Plaintext, _) => EstateManifestEncryption::Plaintext,
    }
}
