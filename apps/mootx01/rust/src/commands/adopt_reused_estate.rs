use std::path::Path;

use genius_locus_kit::{EstateCatalog, EstateRecord};
use persistence_kit::{BackendConfiguration, EstateConfiguration, SchemaDeclaration, SqliteStorage, Storage, StorageError};
use uuid::Uuid;

use super::install::{trash_mgr_store, TrashPath};

pub fn adopt_reused_estate(
    catalog: &mut EstateCatalog,
    record: &EstateRecord,
    configuration: &Path,
    trash: &TrashPath,
) -> Result<(), String> {
    open_reused_estate(&record.database_path())?;
    trash_mgr_store(configuration, trash)?;
    catalog.activate(&record.name).map_err(|e| e.to_string())
}

/// Open and close the estate at `path` to check this build can open it.
/// PersistenceKit opens it with no encryption key and refuses an older layout. An absent file
/// is left for the first serve to create. A zero-length file is only
/// checked against the pre-encryption orphan guard and never opened, so the
/// file stays as found: an open would write to it.
fn open_reused_estate(path: &Path) -> Result<(), String> {
    let Ok(metadata) = std::fs::metadata(path) else {
        return Ok(());
    };
    if metadata.len() == 0 {
        return persistence_kit::check_pre_encryption_orphan(path)
            .map_err(|e| format!("cannot inspect reused estate {}: {e}", path.display()));
    }
    let storage = SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_string_lossy().into_owned(), busy_timeout_secs: 5.0 },
    ))
    .map_err(|e| format_reuse_open_error(e, path))?;
    // The version 0 declaration has no tables: reuse checks the store without declaring tables of its own.
    storage
        .open(&SchemaDeclaration::new("mootx01.install-reuse", 0, vec![]))
        .map_err(|e| format!("cannot upgrade reused estate {}: {e}", path.display()))?;
    storage.close().map_err(|e| format!("cannot inspect reused estate {}: {e}", path.display()))
}

/// The initialization refusal keeps its own text (ESTATEENCRYPTION_SPEC § 7);
/// any other storage error carries the reused estate's path.
fn format_reuse_open_error(error: StorageError, path: &Path) -> String {
    match error {
        StorageError::SqliteInitializeFailed { .. } => error.to_string(),
        _ => format!("cannot inspect reused estate {}: {error}", path.display()),
    }
}

#[cfg(test)]
#[path = "adopt_reused_estate_tests.rs"]
mod tests;
