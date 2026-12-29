// EstateOpenPosture::clear_plaintext_declaration: delete a stale plaintext manifest.

use persistence_kit::estate_migration::EstateFileState;
use persistence_kit::estate_migration::detect_estate_file_state;

use crate::estate_catalog::EstateBackend;
use crate::estate_catalog::EstateCatalog;
use crate::estate_catalog::EstateManifestEncryption;
use crate::estate_catalog::EstateRecord;
use crate::estate_catalog::EstateRecordKind;
use crate::estate_format::EstateFormatVersion;
use super::EstateDeclarationClearError;
use super::EstateOpenPosture;
use super::EstatePostureMismatch;

impl EstateOpenPosture {
    /// Clear a stale plaintext declaration by deleting the estate's
    /// `estate.json`. A plaintext declaration made before format 1.19 records
    /// no owner choice, so it is cleared over a plaintext or absent database
    /// file, and install and upgrade can offer encryption; one the file
    /// contradicts is never cleared.
    ///
    /// `Ok(true)` when the declaration was cleared. `Ok(false)`, with nothing
    /// written, for a record that is not a registered SQLite estate, when
    /// anything is at the legacy `no-encrypt` marker's path (the owner's choice),
    /// when the manifest is absent, refused, not plaintext or at format 1.19 or
    /// later, and over an empty database file. `Contradicted` when the file is
    /// not a plaintext database; `Catalog` when the catalog does not remove the
    /// manifest, which it refuses when anything is at the database path of a
    /// file classed as absent.
    pub fn clear_plaintext_declaration(
        catalog: &EstateCatalog,
        record: &EstateRecord,
    ) -> Result<bool, EstateDeclarationClearError> {
        // `key_path_occupied` is a plain lstat test: a link is not followed, and
        // a marker path that cannot be inspected counts as present.
        if record.backend != EstateBackend::Sqlite
            || record.kind != EstateRecordKind::Registered
            || Self::key_path_occupied(&record.legacy_encryption_opt_out_path())
        {
            return Ok(false);
        }
        let stale = EstateCatalog::read_manifest(record).is_ok_and(|manifest| {
            manifest.encryption == EstateManifestEncryption::Plaintext
                && manifest.format_version < EstateFormatVersion::V1_19
        });
        if !stale {
            return Ok(false);
        }
        match detect_estate_file_state(&record.database_path()) {
            EstateFileState::Plaintext =>
                catalog.unlink_manifest(record).map(|()| true).map_err(EstateDeclarationClearError::Catalog),
            // A directory or a dangling link at the database path can read as
            // absent; `remove_manifest` checks the path by lstat and refuses
            // when anything is there.
            EstateFileState::Absent =>
                catalog.remove_manifest(record).map(|()| true).map_err(EstateDeclarationClearError::Catalog),
            EstateFileState::Ciphertext => Err(EstateDeclarationClearError::Contradicted(
                EstatePostureMismatch::PlaintextDeclaredOnNonPlaintextFile,
            )),
            EstateFileState::Empty => Ok(false),
        }
    }
}
