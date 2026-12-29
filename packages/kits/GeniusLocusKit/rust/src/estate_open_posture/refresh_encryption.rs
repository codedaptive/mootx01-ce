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
    /// Decide what to record without writing. A pending estate keeps its declaration,
    /// including `None`; a transient estate records off or refuses declared encryption.
    /// A registered SQLite estate over a ciphertext file refuses a plaintext or off request, and an
    /// encrypted request under a plaintext or off declaration.
    pub fn refresh_encryption(
        record: &EstateRecord,
        requested: EstateManifestEncryption,
        declaration: Option<EstateManifestEncryption>,
    ) -> Result<Option<EstateManifestEncryption>, EstatePostureMismatch> {
        use EstateManifestEncryption::{Encrypted, Off, Plaintext};
        if record.kind == EstateRecordKind::Transient {
            Self::require_requested_posture(record, declaration.unwrap_or(Off))?;
            return Ok(Some(Off));
        }
        // A ciphertext file is never recorded plaintext or off: a plaintext or off request, and an encrypted
        // request under a plaintext or off declaration (SPEC: a declaration the file contradicts), are refused
        // before any key read and before the off shortcut below can record off without reading the file.
        let contradicts = requested != Encrypted || matches!(declaration, Some(Off | Plaintext));
        if contradicts
            && record.backend == EstateBackend::Sqlite
            && detect_estate_file_state(&record.database_path()) == EstateFileState::Ciphertext
        {
            return Err(EstatePostureMismatch::PlaintextRequestedOnNonPlaintextFile);
        }
        if requested == Off || declaration == Some(Off) {
            return Ok(Some(Off));
        }
        if record.backend != EstateBackend::Sqlite {
            return Ok(Some(requested));
        }
        let database = record.database_path();
        let file = detect_estate_file_state(&database);
        let key_held = || Self::key_path_occupied(&database.parent().unwrap_or_else(|| Path::new("")).join(INSTALL_KEY_FILE));
        let pending = file == EstateFileState::Plaintext && key_held();
        if let Some(declared) = declaration {
            Self::require_posture_for_file(declared, file, pending)?;
        }
        Ok(if pending { declaration } else { Some(requested) })
    }
}
