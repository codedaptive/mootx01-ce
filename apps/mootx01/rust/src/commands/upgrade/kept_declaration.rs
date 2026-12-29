use genius_locus_kit::EstateManifestEncryption;
use persistence_kit::estate_migration::EstateFileState;

pub(super) fn kept_declaration(
    state: EstateFileState,
    declared: Option<EstateManifestEncryption>,
) -> Option<EstateManifestEncryption> {
    match (state, declared) {
        (EstateFileState::Ciphertext, Some(EstateManifestEncryption::Plaintext)) => None,
        _ => declared,
    }
}

#[cfg(test)]
#[path = "kept_declaration_tests.rs"]
mod tests;
