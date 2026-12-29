// EstateOpenPosture::encryption_pending: the read-only R-32 pending answer.

use std::path::Path;

use persistence_kit::INSTALL_KEY_FILE;
use persistence_kit::estate_migration::EstateFileState;
use persistence_kit::estate_migration::detect_estate_file_state;

use crate::estate_catalog::EstateBackend;
use crate::estate_catalog::EstateManifestEncryption;
use crate::estate_catalog::EstateRecord;
use crate::estate_catalog::EstateRecordKind;
use super::EstateOpenPosture;
use super::EstateOpenPostureError;

impl EstateOpenPosture {
    pub fn encryption_pending(record: &EstateRecord) -> Result<bool, EstateOpenPostureError> {
        if let EstateBackend::Postgresql { .. } = record.backend {
            return Ok(false);
        }
        if matches!(Self::manifest_encryption_of(record)?, Some(EstateManifestEncryption::Off | EstateManifestEncryption::Plaintext)) {
            return Ok(false);
        }
        Ok(Self::encryption_pending_file(&record.database_path(), record.kind == EstateRecordKind::Registered))
    }

    fn encryption_pending_file(database: &Path, registered: bool) -> bool {
        if !registered || detect_estate_file_state(database) != EstateFileState::Plaintext {
            return false;
        }
        let directory = database.parent().unwrap_or_else(|| Path::new(""));
        Self::key_path_occupied(&directory.join(INSTALL_KEY_FILE))
    }
}
