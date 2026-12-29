// EstateOpenPosture::require_posture_for_file: the posture table for a requested encryption over a file state.

use persistence_kit::estate_migration::EstateFileState;

use crate::estate_catalog::EstateManifestEncryption;
use super::EstateOpenPosture;
use super::EstatePostureMismatch;

impl EstateOpenPosture {
    /// The posture table shared by the requested-posture check and the
    /// legacy-path check. Plaintext requested over a file classed as ciphertext
    /// (encrypted, or not a database) is refused. Encrypted requested over a
    /// plaintext file is refused unless `pending`: the estate's key is held, so
    /// its encryption is pending. An absent or empty file, a file that matches
    /// the request, and `Off` pass.
    pub(super) fn require_posture_for_file(
        requested: EstateManifestEncryption,
        file: EstateFileState,
        pending: bool,
    ) -> Result<(), EstatePostureMismatch> {
        match (requested, file) {
            (EstateManifestEncryption::Plaintext, EstateFileState::Ciphertext) =>
                Err(EstatePostureMismatch::PlaintextRequestedOnNonPlaintextFile),
            (EstateManifestEncryption::Encrypted, EstateFileState::Plaintext) if !pending =>
                Err(EstatePostureMismatch::EncryptedRequestedOnPlaintextFile),
            _ => Ok(()),
        }
    }
}
