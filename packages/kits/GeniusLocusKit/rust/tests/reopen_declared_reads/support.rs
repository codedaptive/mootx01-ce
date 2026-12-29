//! Shared setup for the reopened-estate suites: the estate path, a plain
//! SQLite storage, provision-and-close, the refusing reopen, the coordinator
//! open and the B-17 outcome reader.

use std::sync::Arc;

use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::coordinator::{EstateKind, EstateLifetime, EstateProvisionParams, SyncMode};
use genius_locus_kit::estate_format::{EstateFormatError, EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};
use uuid::Uuid;

use crate::scratch::ScratchDir;
use crate::undeclared_table_refusal::UndeclaredTableRefusingStorage;

pub(super) const NOW: i64 = 1_790_400_000_000;
const OWNER: &str = "reopen-declared-reads";

pub(super) fn db(scratch: &ScratchDir) -> String { scratch.file("estate.sqlite") }

pub(super) fn models() -> Vec<EmbeddingModelConfig> { vec![EmbeddingModelConfig::Deterministic] }

/// A plaintext SQLite storage over `path`.
pub(super) fn sqlite(path: &str) -> Arc<dyn Storage> {
    Arc::new(SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_string(), busy_timeout_secs: 5.0 },
    )).expect("open SQLite estate"))
}

/// Provision a `kind` estate at `path`, run `seed` on it, and close it.
pub(super) fn provision_and_close(kind: EstateKind, path: &str, seed: impl FnOnce(&mut EstateCoordinator, &EstateHandle)) {
    // The classifier's token is taken on the absent file, before the drawer store creates it.
    let new_database = genius_locus_kit::estate_database_classifier::sqlite_file(std::path::Path::new(path))
        .expect("classify the estate path")
        .expect("an absent estate file is new");
    let store = SqliteDrawerStore::from_path(path, NOW, None, 5.0).expect("SQLite drawer store");
    let storage = store.storage().expect("a SQLite drawer store exposes its storage");
    let mut coord = EstateCoordinator::new();
    let params = EstateProvisionParams {
        estate_name: "Reopen".to_string(), kind, zoom_window_low: 1, zoom_window_high: 10,
        framework_profile: "KnowledgeWork".to_string(), sync_mode: SyncMode::None,
        lifetime: EstateLifetime::Ephemeral,
    };
    let handle = coord
        .provision(new_database, Arc::new(store) as Arc<dyn DrawerStore>, storage, None, OwnerCredentials::new(OWNER), params, models())
        .expect("provision");
    seed(&mut coord, &handle);
    coord.close(&handle).expect("close");
}

/// A new instance over `path`, wrapped so undeclared row operations are refused.
pub(super) fn reopened(path: &str) -> (Arc<UndeclaredTableRefusingStorage>, Arc<dyn Storage>) {
    let wrapper = UndeclaredTableRefusingStorage::wrap(sqlite(path));
    let storage: Arc<dyn Storage> = wrapper.clone();
    (wrapper, storage)
}

/// Open the estate over `storage` through the coordinator, as a host reopen does.
pub(super) fn open(storage: &Arc<dyn Storage>, frozen: bool) -> (EstateCoordinator, EstateHandle) {
    let store: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::with_dyn_storage(Arc::clone(storage), NOW, None).expect("drawer store over the reopened storage"),
    );
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open_with_policy(store, OwnerCredentials::new(OWNER), 1, 10, false, frozen)
        .expect("reopen");
    (coord, handle)
}

#[derive(Debug, PartialEq)]
pub(super) enum Outcome { Accepted, MigrationRequired, Unsupported(EstateFormatVersion), Storage }

pub(super) fn check(storage: &Arc<dyn Storage>) -> Outcome {
    match EstateFormatStore::new(Arc::clone(storage)).require_current() {
        Ok(()) => Outcome::Accepted,
        Err(EstateFormatError::MigrationRequired { .. }) => Outcome::MigrationRequired,
        Err(error @ EstateFormatError::BelowCompiledFloor { .. }) => {
            panic!("require_current must not check the catalog floor: {error}")
        }
        Err(EstateFormatError::Unsupported { found, .. }) => Outcome::Unsupported(found),
        Err(EstateFormatError::Storage(_)) => Outcome::Storage,
    }
}

pub(super) fn assert_nothing_refused(wrapper: &UndeclaredTableRefusingStorage) {
    assert!(wrapper.ledger.refused().is_empty(), "refused: {:?}", wrapper.ledger.refused());
}
