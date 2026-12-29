// ---------------------------------------------------------------------------
// Fixtures and helpers
// Past 150 lines: this folder's one setup file: the backings, the stamps and the expectations every
// piece reads.
// ---------------------------------------------------------------------------

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use genius_locus_kit::estate_database_classifier::sqlite_file;
use genius_locus_kit::estate_format::{EstateFormatError, EstateFormatStore, EstateFormatVersion, MigrationRequiredCause};
use genius_locus_kit::EstateBackingStorage;
use persistence_kit::storage::SchemaKitRenameOutcome;
use persistence_kit::{
    BackendConfiguration, Column, EstateConfiguration, SqliteStorage, Storage, StoragePredicate,
    TypedValue,
};
use uuid::Uuid;

use crate::scratch::ScratchDir;

pub(super) const NOW: i64 = 1_700_000_000;
pub(super) const OWNER: &str = "format-admission-owner";
/// The estate's database file inside its scratch directory.
pub(super) const DB: &str = "estate.sqlite";
/// The format table and its singleton, as `EstateFormatStore` names them.
pub(super) const FORMAT_TABLE: &str = "glk_estate_format";
const FORMAT_KIT: &str = "GLKEstateFormat";
pub(super) const SINGLETON_ID: &str = "estate-format";

/// A file-backed SQLite estate at `dir/estate.sqlite`. The connection opens
/// here; nothing else touches the file until the test does.
pub(super) fn sqlite_backing(dir: &Path) -> Arc<dyn Storage> {
    let path = dir.join(DB).display().to_string();
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 },
    );
    Arc::new(SqliteStorage::new(config).expect("open SQLite estate"))
}

/// A new SQLite backing at `dir/estate.sqlite` for `provision`: the token
/// `sqlite_file` mints for the absent path, taken before the storage is built.
/// Returns the backing to pass and the storage to inspect.
pub(super) fn new_sqlite_backing(dir: &Path) -> (EstateBackingStorage, Arc<dyn Storage>) {
    let new_database = sqlite_file(&dir.join(DB))
        .expect("classify the backing path")
        .expect("an absent backing file is new");
    let storage = sqlite_backing(dir);
    (EstateBackingStorage { storage: Arc::clone(&storage), new_database: Some(new_database) }, storage)
}

pub(super) fn stamp_of(storage: &Arc<dyn Storage>) -> Option<EstateFormatVersion> {
    EstateFormatStore::new(Arc::clone(storage))
        .read_if_present()
        .expect("read the estate format stamp")
}

pub(super) fn stamp_format(backing: &Arc<dyn Storage>, version: EstateFormatVersion) {
    EstateFormatStore::new(Arc::clone(backing))
        .stamp(version, NOW)
        .expect("write the estate format stamp");
}

fn singleton_predicate() -> StoragePredicate {
    StoragePredicate::Eq(
        Column::new(FORMAT_TABLE, "id"),
        TypedValue::Text(SINGLETON_ID.to_string()),
    )
}

fn delete_singleton(backing: &Arc<dyn Storage>) {
    backing
        .row_store()
        .delete(FORMAT_TABLE, &singleton_predicate())
        .expect("remove the format singleton");
}

/// The format-stamp states the admission tests drive. Each is produced by a
/// public storage or format call on a real SQLite estate.
#[derive(Clone, Copy, Debug)]
pub(super) enum Stamp {
    /// The current format, untouched.
    Current,
    /// The format one step below current.
    Historical1_17,
    /// A format well below current.
    Historical1_10,
    /// A format above anything this build serves.
    Future9_9,
    /// An initialized substrate whose format ledger entry and singleton are gone.
    Unstamped,
    /// The format ledger entry is registered and its singleton row is gone.
    MissingSingleton,
    /// The singleton row's `major` holds text, not an integer.
    Malformed,
}

/// What a check or a wire call must do with a stamp state.
pub(super) enum Expect {
    /// Refused with exactly this format error.
    Refused(EstateFormatError),
    /// Refused as a storage failure. The reason is matched by variant only.
    RefusedAsStorage,
    /// Admitted.
    Admitted,
}

impl Stamp {
    pub(super) fn expected(self) -> Expect {
        match self {
            Stamp::Current => Expect::Admitted,
            Stamp::Historical1_17 => Expect::Refused(EstateFormatError::MigrationRequired {
                current: EstateFormatVersion::CURRENT,
                cause: MigrationRequiredCause::FormatStamp { stored: EstateFormatVersion::V1_17, required: EstateFormatVersion::CURRENT },
            }),
            Stamp::Historical1_10 => Expect::Refused(EstateFormatError::MigrationRequired {
                current: EstateFormatVersion::CURRENT,
                cause: MigrationRequiredCause::FormatStamp { stored: EstateFormatVersion::V1_10, required: EstateFormatVersion::CURRENT },
            }),
            Stamp::Future9_9 => Expect::Refused(EstateFormatError::Unsupported {
                found: EstateFormatVersion { major: 9, minor: 9 },
                current: EstateFormatVersion::CURRENT,
            }),
            Stamp::Unstamped => Expect::Refused(EstateFormatError::MigrationRequired {
                current: EstateFormatVersion::CURRENT,
                cause: MigrationRequiredCause::Unstamped,
            }),
            Stamp::MissingSingleton | Stamp::Malformed => Expect::RefusedAsStorage,
        }
    }
}

/// Put `stamp` on a backing that already holds a CURRENT stamp and a layout.
/// The layout is never touched: a tamper changes only what the check reads.
pub(super) fn apply_stamp(backing: &Arc<dyn Storage>, stamp: Stamp) {
    match stamp {
        Stamp::Current => {}
        Stamp::Historical1_17 => stamp_format(backing, EstateFormatVersion::V1_17),
        Stamp::Historical1_10 => stamp_format(backing, EstateFormatVersion::V1_10),
        Stamp::Future9_9 => stamp_format(backing, EstateFormatVersion { major: 9, minor: 9 }),
        Stamp::Unstamped => {
            // The ledger entry moves away and the singleton is deleted: the
            // format is unregistered and has no row, and the layout beside it
            // is the one the writable wire built.
            let outcome = backing
                .rename_schema_kit(FORMAT_KIT, "GLKEstateFormatMoved")
                .expect("move the format ledger entry");
            assert!(
                matches!(outcome, SchemaKitRenameOutcome::Renamed { .. }),
                "precondition: the format ledger entry is registered, got {outcome:?}"
            );
            delete_singleton(backing);
        }
        Stamp::MissingSingleton => delete_singleton(backing),
        Stamp::Malformed => {
            let mut values = BTreeMap::new();
            values.insert("id".to_string(), TypedValue::Text(SINGLETON_ID.to_string()));
            values.insert("major".to_string(), TypedValue::Text("one".to_string()));
            values.insert("minor".to_string(), TypedValue::Int(18));
            values.insert("updated_at".to_string(), TypedValue::Timestamp(NOW));
            backing
                .row_store()
                .upsert(FORMAT_TABLE, values, &["id".to_string()])
                .expect("write a malformed format singleton");
        }
    }
}

/// A SQLite estate with a CURRENT stamp and then `stamp` applied.
pub(super) fn stamped_backing(stamp: Stamp) -> (ScratchDir, Arc<dyn Storage>) {
    let scratch = ScratchDir::new("format-check");
    let backing = sqlite_backing(scratch.path());
    stamp_format(&backing, EstateFormatVersion::CURRENT);
    apply_stamp(&backing, stamp);
    (scratch, backing)
}
