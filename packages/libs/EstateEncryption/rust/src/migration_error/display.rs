//! The Display text of `MigrationError`.

use crate::{INSTALL_KEY_BYTE_COUNT, MigrationError, dotted_version, escaped_for_display};
use std::fmt;

impl fmt::Display for MigrationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MigrationError::SourceNotPlaintext { path } => write!(
                f,
                "refusing to migrate {path}: it is not a readable plaintext SQLite database"
            ),
            MigrationError::Sqlite { step, detail } => {
                write!(f, "estate encryption {step} failed: {detail}")
            }
            MigrationError::VerificationFailed { source, copy } => write!(
                f,
                "the encrypted copy does not match the original and has been deleted; \
                 the original estate is untouched. original: {source} copy: {copy}"
            ),
            MigrationError::SwapFailed { detail } => write!(
                f,
                "estate swap failed — the original plaintext estate is still in place: {detail}"
            ),
            MigrationError::InstallKeyMalformed { path, count } => write!(
                f,
                "install key at {path} is {count} bytes, expected {INSTALL_KEY_BYTE_COUNT}"
            ),
            MigrationError::InstallKeyUnavailable { path, detail } => {
                write!(f, "install key at {path} is unavailable: {detail}")
            }
            // Fixed text (P-1), pinned verbatim by the install-key tests.
            MigrationError::InstallKeyPathOccupied { path, kind } => write!(
                f,
                "install key path {path} is occupied ({kind}), not a key file. MOOTx01 never \
                 deletes, replaces or follows what is there: move it aside, then start again."
            ),
            // K-7 fix-it text. The path, backup and detail are interpolated;
            // the rest is pinned verbatim by the install-key tests.
            MigrationError::InstallKeyUnrecoverable { path, backup, detail } => write!(
                f,
                "the estate key at {path} cannot be read and no usable backup was found at \
                 {backup} ({detail}). MOOTx01 will not make a new key: a new key cannot open \
                 estates encrypted with the old one. Restore db.key (32 bytes, owner-only) to \
                 {path} from your own copy, or restore the backup to {backup}, then start again."
            ),
            // Fixed text (P-1), pinned verbatim by the install-key tests.
            MigrationError::InstallKeyBackupMismatch { path, backup } => write!(
                f,
                "the install key at {path} differs from its backup at {backup}; nothing was \
                 changed. Keep the copy that opens your estates, move the other aside, then \
                 start again."
            ),
            MigrationError::InstallKeyExists { path } => write!(
                f,
                "an install key already exists at {path}; MOOTx01 never replaces an existing key"
            ),
            // Fixed text (P-1), pinned verbatim by the install-key tests.
            MigrationError::InstallKeyDirectoryInUse { path, entry } => write!(
                f,
                "install key at {path} was not removed: its directory still holds {entry}. \
                 Nothing was changed. Remove the estate's files first, then remove the key."
            ),
            // R-78 fix-it text (SPEC § 8.7). The path, backup and estate are
            // interpolated; the rest is pinned verbatim by the install-key tests.
            MigrationError::InstallKeyMissingForEncryptedEstate { path, backup, estate } => write!(
                f,
                "the estate key at {path} and its backup at {backup} are both missing, and {estate} \
                 in the same directory is an encrypted estate. MOOTx01 will not make a new key: a new \
                 key cannot open estates encrypted with the old one. Nothing was written. Restore db.key \
                 (32 bytes, owner-only) to {path} from your own copy, or restore the backup to {backup}, \
                 then start again."
            ),
            // R-93 fix-it text. `recovery` is interpolated unescaped, as the install
            // key paths are; the rest is pinned verbatim by pre_encryption_orphan_tests
            // (T10).
            MigrationError::PreEncryptionOrphan { recovery } => write!(
                f,
                "the estate file is missing and {recovery} holds the estate as it was before \
                 encryption. MOOTx01 will not create a new estate in its place. Nothing was \
                 written. Rename {recovery} back to the estate's own name, without the \
                 .pre-encryption suffix, then start again."
            ),
            // Fixed text, byte-identical with the Swift case; `path` is interpolated
            // once. Pinned verbatim by encrypting_dir_guard_tests (T4).
            MigrationError::EncryptingPathIsDirectory { path } => write!(
                f,
                "refusing to migrate: {path} is a directory, not a leftover encryption copy. \
                 MOOTx01 never deletes a directory there. Nothing was changed. Move it aside, \
                 then start again."
            ),
            // Fixed text, byte-identical with the Swift case. The two numbers are
            // dotted as `major.minor.patch`; the raw `SQLITE_VERSION_NUMBER` is in
            // parentheses so a version can be matched against the floor exactly.
            MigrationError::SqliteVersionBelowFloor { linked, floor } => write!(
                f,
                "the linked SQLite is {} ({linked}), below {} ({floor}), the lowest version this \
                 build supports; nothing was read or written",
                dotted_version(*linked),
                dotted_version(*floor)
            ),
            // Fixed text, byte-identical with the Swift case.
            MigrationError::CipherNotLinked => f.write_str(
                "the linked SQLite has no cipher: PRAGMA cipher_version returned nothing, so an \
                 estate written now would be plaintext; nothing was read or written",
            ),
            MigrationError::CipherInactive { schema } => write!(
                f,
                "the cipher is not active on schema {} after keying: PRAGMA cipher_status did not \
                 return 1, so a write would be plaintext; the open was refused before any write",
                escaped_for_display(schema)
            ),
            MigrationError::SqliteInitializeFailed { rc } => write!(
                f,
                "SQLite failed to initialise in this process (rc={rc}); every open routed through \
                 sqliteOpenV2 is refused until the process restarts, and nothing was opened"
            ),
        }
    }
}
