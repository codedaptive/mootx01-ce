// EstateCatalog::cannot_tell_whether_present: the refusal for an inconclusive lstat.

use std::io;
use std::path::Path;

use super::EstateCatalog;
use super::EstateCatalogError;
use super::EstateRecord;

impl EstateCatalog {
    /// The refusal for an lstat of `path` that failed for a reason other than
    /// "no such file", which proves neither presence nor absence.
    pub(super) fn cannot_tell_whether_present(record: &EstateRecord, path: &Path, error: io::Error) -> EstateCatalogError {
        EstateCatalogError::UnreadableEstateManifest {
            path: record.manifest_path(),
            detail: format!("cannot tell whether {} exists: {error}; nothing removed", path.display()),
        }
    }
}
