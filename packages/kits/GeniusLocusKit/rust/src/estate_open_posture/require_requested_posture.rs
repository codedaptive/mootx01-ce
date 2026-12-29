use std::path::Path;

use persistence_kit::INSTALL_KEY_FILE;
use persistence_kit::estate_migration::EstateFileState;
use persistence_kit::estate_migration::detect_estate_file_state;

use crate::estate_catalog::EstateBackend;
use crate::estate_catalog::EstateManifestEncryption;
use crate::estate_catalog::EstateRecord;
use crate::estate_catalog::EstateRecordKind;
use super::EstateOpenPosture;
use super::EstatePostureMismatch;

impl EstateOpenPosture {
    /// Refuse encryption on transient estates before any file access. For registered
    /// SQLite estates check the request against the file and pending key custody.
    pub fn require_requested_posture(
        record: &EstateRecord,
        requested: EstateManifestEncryption,
    ) -> Result<(), EstatePostureMismatch> {
        if requested == EstateManifestEncryption::Off {
            return Ok(());
        }
        if record.kind == EstateRecordKind::Transient {
            return match requested {
                EstateManifestEncryption::Encrypted => Err(EstatePostureMismatch::EncryptedDeclaredOnTransientEstate),
                _ => Ok(()),
            };
        }
        if record.backend != EstateBackend::Sqlite {
            return Ok(());
        }
        let database = record.database_path();
        let file = detect_estate_file_state(&database);
        // The key path is looked at only when the answer depends on it.
        let pending = requested == EstateManifestEncryption::Encrypted
            && file == EstateFileState::Plaintext
            && Self::key_path_occupied(&database.parent().unwrap_or_else(|| Path::new("")).join(INSTALL_KEY_FILE));
        Self::require_posture_for_file(requested, file, pending)
    }
}
