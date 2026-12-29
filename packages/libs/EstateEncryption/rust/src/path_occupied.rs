//! The `InstallKeyPathOccupied` error for an entry at the key path.

use crate::MigrationError;
use std::path::Path;

pub(crate) fn path_occupied(path: &Path, kind: &str) -> MigrationError {
    MigrationError::InstallKeyPathOccupied {
        path: path.display().to_string(),
        kind: kind.to_string(),
    }
}
