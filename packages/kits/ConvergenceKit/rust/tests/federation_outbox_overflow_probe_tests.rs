// codechi:test rit
// federation_outbox_overflow_probe_tests.rs
//
// Regression test for a one-commit outbox overflow: one commit of more than 1024 row changes
// must reach the Federation outbox in full. The outbox is fed only from the
// storage observe stream; the Rust SQLite observer registry delivers through
// an unbounded std mpsc channel. Twin of the Swift
// FederationOutboxOverflowProbeTests.
//
// Shape of the probe:
//   1. A real SQLite estate (PersistenceKit `SqliteStorage` over a unique
//      scratch file) with the federated `items` table declared in the manifest.
//   2. One warm-up row written through the normal path; wait until the outbox
//      holds exactly 1 entry.
//   3. ONE `Storage::transaction` inserting 1,100 rows with distinct keys. The
//      outbox coalesces only by (table, row key), so each row is its own entry.
//   4. Settle: poll `_fed_outbox` until it reaches 1,101. The 30-second
//      deadline only bounds a failure.
//   5. Assert exactly 1,101 entries (1 warm-up + 1,100 from the commit). A
//      shortfall is the outbox overflow finding. Setup failures panic with a `setup:`
//      prefix, so they cannot be mistaken for a shortfall.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use convergence_kit::{
    ConflictPolicy, FederationRelay, FederationSyncEngine, LocalIdentity, SyncDirection,
    SyncEngine, SyncManifest, SyncedTable,
};
use persistence_kit::{
    BackendConfiguration, ColumnDeclaration, ColumnType, EstateConfiguration, IsolationLevel,
    SchemaDeclaration, SqliteStorage, Storage, StorageTransaction, TableDeclaration, TypedValue,
};
use uuid::Uuid;

/// Rows inserted by the single transaction under test.
const ROW_COUNT: usize = 1100;
/// Deadline for the warm-up row to reach the outbox.
const WARM_UP_DEADLINE: Duration = Duration::from_secs(10);
/// Bound on the settle wait; it only bounds a failure.
const SETTLE_DEADLINE: Duration = Duration::from_secs(30);

// ----- helpers ---------------------------------------------------------------

/// A unique scratch directory holding the probe's SQLite file. The directory
/// is removed on drop. Its name is unique, so no `db.key` or `.pre-encryption`
/// sibling can be found there, and the open stays plaintext with no key
/// backup written outside the scratch directory.
struct ScratchDir(PathBuf);

impl ScratchDir {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("k356-outbox-probe-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("setup: create probe scratch directory");
        ScratchDir(dir)
    }

    fn db_path(&self) -> String {
        self.0.join("estate.sqlite").to_string_lossy().into_owned()
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "test-kit",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![
                ColumnDeclaration::new("id", ColumnType::Uuid),
                ColumnDeclaration::new("note", ColumnType::Text),
            ],
            vec!["id".to_string()],
        )],
    )
}

fn manifest() -> SyncManifest {
    SyncManifest::new(
        "test-kit",
        1,
        "zone-test",
        vec![SyncedTable::new("items", "id")
            .with_direction(SyncDirection::Bidirectional)
            .with_conflict_policy(ConflictPolicy::LastWriterWinsByHLC)],
    )
}

fn item_values(id: Uuid, note: &str) -> BTreeMap<String, TypedValue> {
    let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
    values.insert("id".to_string(), TypedValue::Uuid(id));
    values.insert("note".to_string(), TypedValue::Text(note.to_string()));
    values
}

/// Count rows in the durable `_fed_outbox` table. A read error panics: it must
/// not be counted as an empty outbox.
fn outbox_count(storage: &dyn Storage) -> usize {
    storage
        .row_store()
        .count("_fed_outbox", None)
        .expect("setup: count _fed_outbox rows")
}

/// Poll `done` every 20 ms until it returns true or `deadline` elapses.
/// Returns whether `done` became true.
fn wait_until(deadline: Duration, mut done: impl FnMut() -> bool) -> bool {
    let until = Instant::now() + deadline;
    loop {
        if done() {
            return true;
        }
        if Instant::now() >= until {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Poll `_fed_outbox` until it holds `expected` entries, bounded by
/// `SETTLE_DEADLINE`. Returns the last count read.
fn settle_outbox(storage: &dyn Storage, expected: usize) -> usize {
    wait_until(SETTLE_DEADLINE, || outbox_count(storage) == expected);
    outbox_count(storage)
}

// ----- One commit of 1,100 rows ---------------------------------------

/// One SQLite transaction inserts 1,100 rows into a federated table. The
/// engine's observer must append every row to `_fed_outbox`: 1 warm-up entry
/// plus 1,100 entries from the commit, 1,101 in total.
#[test]
fn single_transaction_of_1100_rows_fills_outbox_with_1100_entries() {
    let scratch = ScratchDir::new();
    let sqlite = Arc::new(
        SqliteStorage::new(EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Sqlite {
                path: scratch.db_path(),
                busy_timeout_secs: 5.0,
            },
        ))
        .expect("setup: open SQLite estate"),
    );
    sqlite.open(&schema()).expect("setup: open items schema");
    let storage: Arc<dyn Storage> = sqlite;

    let mut engine = FederationSyncEngine::new(
        Arc::new(LocalIdentity::generate()),
        Arc::new(FederationRelay::new()),
    );
    engine
        .enable(manifest(), storage.clone())
        .expect("setup: enable Federation engine");

    // Warm-up: one row through the normal write path. Wait until the observer
    // has appended it, so the subscription is live before the commit.
    storage
        .row_store()
        .upsert("items", item_values(Uuid::new_v4(), "warm-up"), &["id".to_string()])
        .expect("setup: warm-up upsert");
    let warmed = wait_until(WARM_UP_DEADLINE, || outbox_count(&*storage) == 1);
    assert!(
        warmed,
        "setup: warm-up row never reached _fed_outbox (count {}) within {:?}",
        outbox_count(&*storage),
        WARM_UP_DEADLINE
    );

    // The single commit under test: 1,100 inserts with distinct keys.
    storage
        .transaction(IsolationLevel::Serializable, &mut |txn: &dyn StorageTransaction| {
            let rows = txn.row_store();
            for n in 0..ROW_COUNT {
                rows.insert("items", item_values(Uuid::new_v4(), &format!("bulk-{n}")))?;
            }
            Ok(())
        })
        .expect("setup: 1,100-row transaction must commit");

    let expected = ROW_COUNT + 1;
    let observed = settle_outbox(&*storage, expected);

    // Stop the observer workers before asserting, so a failure leaves no
    // worker writing into the scratch file.
    engine.disable().expect("teardown: disable Federation engine");

    let shortfall = expected.saturating_sub(observed);
    eprintln!(
        "K-356 rust probe: observed {observed} _fed_outbox entries \
         (expected {expected}; {} from the commit of {ROW_COUNT})",
        observed.saturating_sub(1)
    );
    assert_eq!(
        observed, expected,
        "K-356: one {ROW_COUNT}-row commit left {observed} _fed_outbox entries, \
         expected {expected} (1 warm-up + {ROW_COUNT}); shortfall {shortfall}"
    );
}
