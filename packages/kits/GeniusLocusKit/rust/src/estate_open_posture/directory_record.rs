// EstateOpenPosture::directory_record: the record of the directory holding a database file.

use std::path::Path;

use crate::estate_catalog::EstateRecord;
use super::EstateOpenPosture;

impl EstateOpenPosture {
    /// The record of the estate whose directory holds `database`, named by the
    /// directory's last component, or "" when it has none. A bare file name
    /// names the working directory, as a file URL does in Swift; when that
    /// cannot be read the directory stays empty.
    ///
    /// The name is taken as text, lossily, so a directory name that is not
    /// UTF-8 still goes through the catalog's gate: its manifest is read and
    /// judged like any other, never skipped as if it declared nothing.
    pub(super) fn directory_record(database: &Path) -> EstateRecord {
        let directory = match database.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => parent.to_path_buf(),
            _ => std::env::current_dir().unwrap_or_default(),
        };
        let name = directory.file_name().unwrap_or_default().to_string_lossy().into_owned();
        EstateRecord::new(name, directory)
    }
}
