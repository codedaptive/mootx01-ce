// EstateOpenPosture::require_legacy_posture: check a legacy database before it is relocated.

use std::path::Path;

use persistence_kit::INSTALL_KEY_FILE;
use persistence_kit::estate_migration::EstateFileState;
use persistence_kit::estate_migration::detect_estate_file_state;

use crate::estate_catalog::EstateManifestEncryption;
use super::EstateOpenPosture;
use super::EstatePostureMismatch;

impl EstateOpenPosture {
    /// Check the legacy database at `database`, and the key file beside it,
    /// against the `requested` encryption. Reads only: nothing is relocated or
    /// written.
    ///
    /// Callers run it on the legacy database before anything is resolved or
    /// relocated, so no key is minted at the new path while a legacy key
    /// exists. A key beside an absent or empty database is refused whatever
    /// `requested` is. No legacy database and no legacy key passes: there is
    /// nothing to relocate, and a fresh install does not refuse. Over a file
    /// with content, `Off` passes, plaintext is refused on a file that is not a
    /// plaintext database, and encrypted is refused on a plaintext file with no
    /// key.
    pub fn require_legacy_posture(
        database: &Path,
        requested: EstateManifestEncryption,
    ) -> Result<(), EstatePostureMismatch> {
        let directory = database.parent().unwrap_or(Path::new(""));
        let key_held = Self::key_path_occupied(&directory.join(INSTALL_KEY_FILE));
        let file = detect_estate_file_state(database);
        if key_held && matches!(file, EstateFileState::Absent | EstateFileState::Empty) {
            return Err(EstatePostureMismatch::KeyHeldForAbsentLegacyDatabase);
        }
        Self::require_posture_for_file(requested, file, key_held)
    }
}
