// EstateCatalog::unlink_manifest: delete a registered SQLite estate's manifest.

use super::EstateCatalog;
use super::EstateCatalogError;
use super::EstateRecord;

impl EstateCatalog {
    /// Delete `estate.json` of the registered SQLite estate matching `expected`,
    /// the record the caller inspected. The database path is never inspected:
    /// the caller has decided from the database file that the manifest goes.
    /// Touches no other file. The refusals, in order, are `remove_manifest`'s
    /// without its database check: `UnknownName`, `RecordMismatch`,
    /// `NotSqliteEstate`, then `UnreadableEstateManifest` when
    /// `verify_files_stay_inside` refuses the estate, when the lstat of the
    /// manifest path fails for a reason other than "no such file", or when the
    /// manifest path holds something other than a regular file.
    ///
    /// For a matching record, no manifest or no estate directory is success and
    /// creates nothing. A failed removal is `UnwritableCatalog` naming the manifest.
    pub(crate) fn unlink_manifest(&self, expected: &EstateRecord) -> Result<(), EstateCatalogError> {
        Self::unlink_verified_manifest(self.matching_sqlite_record(expected)?)
    }
}
