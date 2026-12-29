use std::sync::Arc;

use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use persistence_kit::{EstateEncryptionConfig, InstallKeyBackup, ResidencyHint, SqliteStorage};

use super::sqlite_estate_configuration;

/// Opens a live store with `from_path_with_config`, which switches the journal
/// to WAL and rewrites a rollback-journal estate's header. A frozen open instead
/// activates admitted storage without changing the journal and requires a
/// persisted identity. `admit` never restores or mints `db.key`, so it refuses
/// an encrypted estate whose required key is missing.
pub(super) fn open_sqlite_store(
    path: &str,
    now_millis: i64,
    install_key_backup: Option<InstallKeyBackup>,
    residency_hint: ResidencyHint,
    encryption_config: EstateEncryptionConfig,
    frozen: bool,
) -> Result<Arc<dyn DrawerStore>, String> {
    let config = sqlite_estate_configuration(path, install_key_backup, residency_hint, encryption_config);
    let refused = |reason: &dyn std::fmt::Display| format!("aria-mcp: cannot open SQLite estate at {path:?}: {reason}");
    let store = if frozen {
        let storage = SqliteStorage::admit(config).map_err(|e| refused(&e))?.ok_or_else(|| {
            refused(&format_args!("the database at {path} disappeared before it could be opened"))
        })?;
        storage.activate_frozen().map_err(|e| refused(&e))?;
        SqliteDrawerStore::from_storage(Arc::new(storage), now_millis, None, true)
    } else {
        SqliteDrawerStore::from_path_with_config(config, now_millis, None)
    }
    .map_err(|e| refused(&e))?;
    Ok(Arc::new(store))
}
