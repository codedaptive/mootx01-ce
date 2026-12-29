// codechi:test rit
//! Twin of the core `estate_format_wire_guard_tests` check group, on the same
//! stamp vectors, plus the retained offline upgrade.
//!
//! The standalone stamp-check vectors use SQLite files: disk comparisons cover
//! the main database and its `-wal` (presence and bytes), and the directory listing.
//! The `-shm` file is excluded because SQLite writes reader marks into it.
//! The offline upgrade cases use in-memory estates; their check nonwrite evidence
//! is the storage write log, not a disk comparison.

use std::path::Path;
use std::sync::Arc;

use corpus_kit::index_state_store::{CorpusIndexState, CorpusIndexStateStore};
use corpus_kit_providers::default_ensemble;
use genius_locus_kit::estate_format::{EstateFormatError, EstateFormatStore, EstateFormatVersion, MigrationRequiredCause};
use genius_locus_kit::EstateCoordinator;
use genius_locus_kit_migrations::MigrationChainExt;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::{
    BackendConfiguration, Column, EstateConfiguration, SqliteStorage, Storage, StoragePredicate,
    TypedValue,
};
use uuid::Uuid;

use crate::estate_format_write_log::{disk_state, CountingStorage, DiskState};
use crate::scratch::ScratchDir;

const NOW: i64 = 1_790_400_000_000;
const OWNER: &str = "format-check-only";
const DB: &str = "estate.sqlite";
const FORMAT_TABLE: &str = "glk_estate_format";
const SINGLETON_ID: &str = "estate-format";

/// A file-backed SQLite estate at `dir/estate.sqlite`.
fn sqlite_backing(dir: &Path) -> Arc<dyn Storage> {
    let path = dir.join(DB).display().to_string();
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 },
    );
    Arc::new(SqliteStorage::new(config).expect("open SQLite estate"))
}

fn stamp_of(storage: &Arc<dyn Storage>) -> Option<EstateFormatVersion> {
    EstateFormatStore::new(Arc::clone(storage))
        .read_if_present()
        .expect("read the estate format stamp")
}

fn stamp_format(storage: &Arc<dyn Storage>, version: EstateFormatVersion) {
    EstateFormatStore::new(Arc::clone(storage))
        .stamp(version, NOW)
        .expect("write the estate format stamp");
}

fn delete_singleton(storage: &Arc<dyn Storage>) {
    let predicate = StoragePredicate::Eq(
        Column::new(FORMAT_TABLE, "id"),
        TypedValue::Text(SINGLETON_ID.to_string()),
    );
    storage
        .row_store()
        .delete(FORMAT_TABLE, &predicate)
        .expect("remove the format singleton");
}

/// An estate on SQLite with its LocusKit layout initialized, and then the format
/// state `setup` produces on it. The layout is the LocusKit schema declaration
/// opened directly on the storage: `InMemoryDrawerStore::with_dyn_storage` is
/// compiled only under the `test-seams` feature, which this test program does
/// not enable.
fn initialized_backing(dir: &Path, setup: impl FnOnce(&Arc<dyn Storage>)) -> Arc<dyn Storage> {
    let backing = sqlite_backing(dir);
    backing
        .open(&locus_kit::schema::schema())
        .expect("initialize the LocusKit layout");
    setup(&backing);
    backing
}

/// Run `require_current` on the estate `setup` builds, through a counting
/// storage. Returns the result, the write attempts, and the disk before and
/// after the call.
fn check_on_disk(
    setup: impl FnOnce(&Arc<dyn Storage>),
) -> (Result<(), EstateFormatError>, Vec<String>, DiskState, DiskState) {
    let scratch = ScratchDir::new("format-check-only");
    let backing = initialized_backing(scratch.path(), setup);
    let before = disk_state(scratch.path(), DB);
    let (counted, log) = CountingStorage::wrap(Arc::clone(&backing));
    let result = EstateFormatStore::new(counted).require_current();
    let after = disk_state(scratch.path(), DB);
    (result, log.attempts(), before, after)
}

/// The 1.17 fixture, seeded the way the 1.17 to 1.18 hop's own tests seed it:
/// the corpus index state with one live row and two tombstones, one of them
/// written without bit 16, then the historical stamp.
fn seed_historical_1_17(backing: &Arc<dyn Storage>) {
    backing
        .migrate(&CorpusIndexStateStore::schema_declaration())
        .expect("corpus index state layout");
    stamp_format(backing, EstateFormatVersion::V1_17);
    let index_state = CorpusIndexStateStore::new(Arc::clone(backing));
    for id in ["live", "legacy", "marked"] {
        index_state
            .advance(&CorpusIndexState {
                content_id: id.to_string(),
                revision: 3,
                digest: format!("digest-{id}"),
                index_version: 1,
                applied_cursor: Some(format!("cursor-{id}")),
                updated_at_millis: NOW,
                operational_bitmap: 0,
            })
            .expect("seed corpus index state");
    }
    index_state.soft_remove("legacy", NOW, false).expect("tombstone without bit 16");
    index_state.soft_remove("marked", NOW, true).expect("tombstone with bit 16");
}

#[test]
fn check_admits_current_without_writes() {
    let (result, attempts, before, after) =
        check_on_disk(|backing| stamp_format(backing, EstateFormatVersion::CURRENT));
    assert_eq!(result, Ok(()));
    assert!(attempts.is_empty(), "the check wrote: {attempts:?}");
    assert_eq!(before, after, "the check moved or changed estate files");
}

#[test]
fn check_refuses_1_10_exactly_without_writes() {
    let (result, attempts, before, after) =
        check_on_disk(|backing| stamp_format(backing, EstateFormatVersion::V1_10));
    assert_eq!(
        result,
        Err(EstateFormatError::MigrationRequired {
            current: EstateFormatVersion::CURRENT,
            cause: MigrationRequiredCause::FormatStamp { stored: EstateFormatVersion::V1_10, required: EstateFormatVersion::CURRENT },
        })
    );
    assert!(attempts.is_empty(), "the check wrote: {attempts:?}");
    assert_eq!(before, after, "the check moved or changed estate files");
}

#[test]
fn check_refuses_future_9_9_exactly_without_writes() {
    let future = EstateFormatVersion { major: 9, minor: 9 };
    let (result, attempts, before, after) = check_on_disk(|backing| stamp_format(backing, future));
    assert_eq!(
        result,
        Err(EstateFormatError::Unsupported { found: future, current: EstateFormatVersion::CURRENT })
    );
    assert!(attempts.is_empty(), "the check wrote: {attempts:?}");
    assert_eq!(before, after, "the check moved or changed estate files");
}

#[test]
fn check_reports_an_unstamped_initialized_estate_as_migration_required_without_writes() {
    let (result, attempts, before, after) = check_on_disk(|_| {});
    assert_eq!(
        result,
        Err(EstateFormatError::MigrationRequired {
            current: EstateFormatVersion::CURRENT,
            cause: MigrationRequiredCause::Unstamped,
        })
    );
    assert!(attempts.is_empty(), "the check wrote: {attempts:?}");
    assert_eq!(before, after, "the check moved or changed estate files");
}

#[test]
fn check_reports_a_registered_missing_singleton_as_storage_without_writes() {
    let (result, attempts, before, after) = check_on_disk(|backing| {
        stamp_format(backing, EstateFormatVersion::CURRENT);
        delete_singleton(backing);
    });
    assert!(
        matches!(result, Err(EstateFormatError::Storage(_))),
        "a registered missing singleton is a Storage failure, got {result:?}"
    );
    assert!(attempts.is_empty(), "the check wrote: {attempts:?}");
    assert_eq!(before, after, "the check moved or changed estate files");
}

#[test]
fn check_reports_a_malformed_singleton_as_storage_without_writes() {
    let (result, attempts, before, after) = check_on_disk(|backing| {
        stamp_format(backing, EstateFormatVersion::CURRENT);
        let mut values = std::collections::BTreeMap::new();
        values.insert("id".to_string(), TypedValue::Text(SINGLETON_ID.to_string()));
        values.insert("major".to_string(), TypedValue::Text("one".to_string()));
        values.insert("minor".to_string(), TypedValue::Int(18));
        values.insert("updated_at".to_string(), TypedValue::Timestamp(NOW));
        backing
            .row_store()
            .upsert(FORMAT_TABLE, values, &["id".to_string()])
            .expect("write a malformed format singleton");
    });
    assert!(
        matches!(result, Err(EstateFormatError::Storage(_))),
        "a malformed singleton is a Storage failure, got {result:?}"
    );
    assert!(attempts.is_empty(), "the check wrote: {attempts:?}");
    assert_eq!(before, after, "the check moved or changed estate files");
}

/// The 1.17 estate is refused by the check, and the check writes nothing to it.
/// Then the explicit offline chain converts it, and the check passes.
///
/// The estate is an in-memory LocusKit estate, opened the way the chain's own
/// precedent opens one, so the chain converts the same storage the check reads.
/// An in-memory estate has no file, so the write log is the nonwrite evidence
/// here; the file-level comparison is in the check tests above.
#[test]
fn historical_1_17_is_refused_by_the_check_then_converted_by_the_explicit_offline_chain() {
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).expect("in-memory drawer store"));
    let storage: Arc<dyn Storage> = store.storage().expect("InMemoryDrawerStore exposes storage");
    seed_historical_1_17(&storage);
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(store as Arc<dyn DrawerStore>, OwnerCredentials::new(OWNER), 0, 100)
        .expect("open the historical estate");

    let (counted, log) = CountingStorage::wrap(Arc::clone(&storage));
    let refused = EstateFormatStore::new(counted).require_current();
    assert_eq!(
        refused,
        Err(EstateFormatError::MigrationRequired {
            current: EstateFormatVersion::CURRENT,
            cause: MigrationRequiredCause::FormatStamp { stored: EstateFormatVersion::V1_17, required: EstateFormatVersion::CURRENT },
        })
    );
    assert!(log.attempts().is_empty(), "the check wrote: {:?}", log.attempts());
    assert_eq!(stamp_of(&storage), Some(EstateFormatVersion::V1_17), "the check left the stamp");

    coord
        .upgrade_estate(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), &crate::upgrade_queue::upgrade_queue(), NOW, default_ensemble())
        .expect("the explicit offline chain converts 1.17 to current");
    assert_eq!(
        EstateFormatStore::new(Arc::clone(&storage)).require_current(),
        Ok(()),
        "the check passes once the offline chain has converted the estate"
    );
    assert_eq!(stamp_of(&storage), Some(EstateFormatVersion::CURRENT));
}

/// The unstamped in-memory estate is refused by the check, and by the explicit
/// offline chain too: an initialized database with no stamp is migration
/// required (S-195, S-213), never stamped current. As in the 1.17 case, the
/// estate is in memory and the write log is the nonwrite evidence.
#[test]
fn unstamped_initialized_estate_is_refused_by_the_check_and_by_the_offline_chain() {
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).expect("in-memory drawer store"));
    let storage: Arc<dyn Storage> = store.storage().expect("InMemoryDrawerStore exposes storage");
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(store as Arc<dyn DrawerStore>, OwnerCredentials::new(OWNER), 0, 100)
        .expect("open the unstamped estate");

    let (counted, log) = CountingStorage::wrap(Arc::clone(&storage));
    let refused = EstateFormatStore::new(counted).require_current();
    assert_eq!(
        refused,
        Err(EstateFormatError::MigrationRequired {
            current: EstateFormatVersion::CURRENT,
            cause: MigrationRequiredCause::Unstamped,
        })
    );
    assert!(log.attempts().is_empty(), "the check wrote: {:?}", log.attempts());
    assert_eq!(stamp_of(&storage), None, "the check left the estate unstamped");

    assert_eq!(
        coord.upgrade_estate(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), &crate::upgrade_queue::upgrade_queue(), NOW, default_ensemble()),
        Err(genius_locus_kit_migrations::MigrationChainError::MigrationRequired { cause: MigrationRequiredCause::Unstamped }),
        "the explicit offline chain refuses an unstamped estate"
    );
    assert_eq!(stamp_of(&storage), None, "the chain left the estate unstamped");
}
