//! `classify_sqlite_estate`: the SQLite open's steps before anything can write the file.

use genius_locus_kit::estate_database_classifier::sqlite_file;
use genius_locus_kit::NewEstateDatabase;

use crate::admit_existing_sqlite_estate::admit_existing_sqlite_estate;

use super::{estate_format_reason, FROZEN_SQLITE_FIRST_RUN_REFUSED};

/// True when nothing is at `path` or it is a zero-length regular file: the
/// estates a frozen open refuses as a first run. Metadata only (`lstat`), so it
/// can answer before `sqlite_file` and even when the parent directory does not
/// exist; a symbolic link is not absent here, and `sqlite_file` refuses it.
fn sqlite_estate_absent(path: &str) -> bool {
    match std::fs::symlink_metadata(path) {
        Ok(metadata) => metadata.file_type().is_file() && metadata.len() == 0,
        Err(error) => error.kind() == std::io::ErrorKind::NotFound,
    }
}

pub(super) fn classify_sqlite_estate(
    path: &str,
    frozen: bool,
    offline_upgrade: bool,
) -> Result<Option<NewEstateDatabase>, String> {
    if frozen && sqlite_estate_absent(path) {
        return Err(FROZEN_SQLITE_FIRST_RUN_REFUSED.to_string());
    }
    let parent = std::path::Path::new(path).parent().filter(|parent| !frozen && !parent.as_os_str().is_empty());
    if let Some(parent) = parent {
        std::fs::create_dir_all(parent).map_err(|error| {
            format!("aria-mcp: cannot open SQLite estate at {path:?}: cannot create the estate directory: {error}")
        })?;
    }
    let new_database = sqlite_file(std::path::Path::new(path)).map_err(|error| {
        format!("aria-mcp: cannot open SQLite estate at {path:?}: {}", estate_format_reason(&error))
    })?;
    if new_database.is_none() && (frozen || !offline_upgrade) {
        admit_existing_sqlite_estate(path)?;
    }
    Ok(new_database)
}
