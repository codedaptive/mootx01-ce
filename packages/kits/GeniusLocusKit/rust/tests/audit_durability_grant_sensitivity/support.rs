// Shared setup for the audit durability suites: the time constants, the
// durable SQLite backend and its cleanup guard, a live estate and grant options.

use std::sync::Arc;
use uuid::Uuid;

use genius_locus_kit::{
    CustodyMode, EstateCoordinator, GrantLifetime, GrantOptions, GrantScope, ReSharePermission,
};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::{
    inmemory::InMemoryStorage, BackendConfiguration, EstateConfiguration, SqliteStorage,
};

// NOW is epoch MILLISECONDS: the unit `open_hydrating` and the store's `now` take.
// NOW_F64 is the same instant in Unix SECONDS, the unit `issue_grant` and
// `revoke_grant` take. NOW_MS is NOW itself (already milliseconds).
// Never call std::time inside a test — all time enters through `now`.
pub(super) const NOW: i64 = 1_750_000_000_000;
pub(super) const NOW_F64: f64 = (NOW / 1000) as f64;
pub(super) const NOW_MS: i64 = NOW;

// MARK: - Helpers (mirrors hydrate_parity/support.rs's SQLite scaffold)

pub(super) fn make_sqlite() -> (SqliteStorage, std::path::PathBuf) {
    let path = std::env::temp_dir()
        .join(format!("glk-audit-durability-{}.sqlite", Uuid::new_v4()));
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage = SqliteStorage::new(config).expect("open sqlite for audit durability test");
    (storage, path)
}

fn cleanup_sqlite(path: &std::path::Path) {
    let _ = std::fs::remove_file(path);
    let _ = std::fs::remove_file(format!("{}-wal", path.display()));
    let _ = std::fs::remove_file(format!("{}-shm", path.display()));
}

pub(super) struct SqliteCleanup(pub(super) std::path::PathBuf);
impl Drop for SqliteCleanup {
    fn drop(&mut self) {
        cleanup_sqlite(&self.0);
    }
}

/// Open a fresh estate on a fresh in-memory backend, returning the
/// coordinator, handle, and the retained `Storage` so the caller can flush
/// it later. Mirrors `sensitivity_audit_verbs.rs`'s `open_coord`, except it
/// also hands back the storage (needed for `glk_flush`).
pub(super) fn open_coord() -> (EstateCoordinator, genius_locus_kit::EstateHandle, Arc<InMemoryStorage>) {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let mut coord = EstateCoordinator::new();
    let drawer_store: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::with_storage(storage.clone(), NOW, None)
            .expect("InMemoryDrawerStore::with_storage"),
    );
    let handle = coord
        .open_with_federation(drawer_store, OwnerCredentials::new("owner-audit-durability"), 0, 100, true)
        .expect("open");
    (coord, handle, storage)
}

pub(super) fn grant_options() -> GrantOptions {
    GrantOptions {
        grantee_estate_id: Uuid::new_v4(),
        scope: GrantScope::WholeEstate,
        custody_mode: CustodyMode::HandedOver,
        lifetime: GrantLifetime::Permanent,
        content_level: 0,
        re_share_permission: ReSharePermission::None,
    }
}
