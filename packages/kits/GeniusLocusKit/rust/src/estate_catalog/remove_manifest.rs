// EstateCatalog::remove_manifest: delete the manifest of an estate with no database.

use std::fs;
use std::io;

use super::EstateCatalog;
use super::EstateCatalogError;
use super::EstateRecord;

impl EstateCatalog {
    /// Delete `estate.json` of the registered SQLite estate matching `expected`,
    /// the record the caller inspected, whose database file is absent. Writes
    /// nothing and touches no other file. These validation refusals precede removal:
    /// - `UnknownName` when no registered record carries `expected.name`; a
    ///   transient record of the same name does not count, even if expected.
    /// - `RecordMismatch` when `expected` is not registered, or its directory
    ///   under `lexical_directory_key` (`.` dropped, a `..` cancels the normal
    ///   component before it, a `..` at the root clamps to the root) or its full
    ///   backend differs from the registered record. This check precedes all
    ///   filesystem and backend gates; symbolic-link aliases, case variants and
    ///   Unicode-equivalent spellings do not match. The error carries both
    ///   records' directories as held, not their comparison keys.
    /// - `NotSqliteEstate` when the matching estate is not on SQLite.
    /// - `DatabaseFilePresent` when anything is at the database path.
    /// - `UnreadableEstateManifest` when `verify_files_stay_inside` refuses the
    ///   estate (a symbolic-linked directory or owned file), when the manifest
    ///   path holds something other than a regular file, or when the lstat of
    ///   the database or manifest path fails for a reason other than "no such
    ///   file".
    ///
    /// For a matching record, no manifest or no estate directory is success and
    /// creates nothing. A failed removal is `UnwritableCatalog` naming the manifest.
    /// The comparison uses this receiver's in-memory snapshot without reloading
    /// the catalog; it provides no atomicity guarantee against concurrent changes.
    pub fn remove_manifest(&self, expected: &EstateRecord) -> Result<(), EstateCatalogError> {
        let record = self.matching_sqlite_record(expected)?;
        // `symlink_metadata` describes the path itself without following a link,
        // so a dangling link counts as present. Only the database file is
        // checked; its sidecars and the queue, vectors and lease files are not.
        // Only "no such file" (ENOENT, `NotFound`) proves absence; any other
        // lstat failure proves neither, so the call refuses.
        let database = record.database_path();
        match fs::symlink_metadata(&database) {
            Ok(_) => Err(EstateCatalogError::DatabaseFilePresent { path: database }),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Self::unlink_verified_manifest(record),
            Err(error) => Err(Self::cannot_tell_whether_present(record, &database, error)),
        }
    }
}
