//! Setup: the state oracle, the notification feed and the refusal assertions.

use super::*;

// ─────────────────────────────────────────────────────────────────
// State oracle and notification feed
// ─────────────────────────────────────────────────────────────────

/// What a refused call could change, read through the public API: the ledger
/// for each kit named, presence of the table under test and of `extra`, whether
/// the estate holds any table, and the decoded rows of the table under test.
#[derive(Debug, PartialEq)]
pub(super) struct Observed {
    pub(super) ledger: Vec<StorageResult<SchemaLedgerVersion>>,
    pub(super) present: [StorageResult<bool>; 2],
    pub(super) empty: StorageResult<bool>,
    pub(super) rows: StorageResult<Vec<BTreeMap<String, TypedValue>>>,
}

pub(super) fn snapshot_state(storage: &dyn Storage, kits: &[&str], table: &str) -> Observed {
    Observed {
        ledger: kits.iter().map(|kit| storage.schema_ledger_version_for(kit)).collect(),
        present: [storage.table_exists(table), storage.table_exists("extra")],
        empty: storage.has_no_tables(),
        rows: storage
            .row_store()
            .query(table, None, &[], None, None)
            .map(|rows| rows.into_iter().map(|row| row.values).collect()),
    }
}

/// The change feed for `table`, subscribed before the calls it watches.
pub(super) fn change_feed(storage: &dyn Storage, table: &str) -> Receiver<TableChange> {
    storage
        .observer()
        .observe(
            table,
            BTreeSet::from([StorageEvent::Insert, StorageEvent::Update, StorageEvent::Delete]),
        )
        .expect("observe the table")
}

/// Writes one more drawer and waits for the feed to deliver it, so the empty
/// notification check cannot pass because the feed is dead.
pub(super) fn feed_is_live(storage: &dyn Storage, feed: &Receiver<TableChange>) {
    storage.row_store().insert("drawers", drawer_row()).expect("insert a second drawer");
    let change = feed.recv_timeout(Duration::from_secs(5)).expect("the feed delivers the insert");
    assert!(matches!(change.event, StorageEvent::Insert), "the feed reports the insert");
}

// ─────────────────────────────────────────────────────────────────
// Assertions
// ─────────────────────────────────────────────────────────────────

pub(super) fn assert_refused<T: std::fmt::Debug>(result: StorageResult<T>, call: String) {
    assert!(
        matches!(result, Err(StorageError::ConstraintViolation { .. })),
        "{call} must be refused with ConstraintViolation, got {result:?}"
    );
}

pub(super) fn assert_rename_refused(storage: &dyn Storage, old: &str, new: &str) {
    assert_refused(storage.rename_schema_kit(old, new), format!("rename {old:?} to {new:?}"));
}

/// An estate with no table and no ledger: nothing was created by the refused call.
pub(super) fn assert_empty(storage: &dyn Storage, call: String) {
    assert_eq!(storage.has_no_tables(), Ok(true), "{call} must leave no table behind");
    assert_eq!(
        storage.schema_ledger_version_for(OLD_KIT),
        Ok(SchemaLedgerVersion::Absent),
        "{call} must leave no ledger behind"
    );
}

/// Inserts one drawer carrying `payload` and reads its `payload_id` back through `query`.
pub(super) fn payload_after_insert(storage: &dyn Storage, payload: Uuid) -> Option<TypedValue> {
    storage
        .row_store()
        .insert(
            "drawers",
            BTreeMap::from([
                ("id".to_string(), TypedValue::Uuid(Uuid::new_v4())),
                ("payload_id".to_string(), TypedValue::Uuid(payload)),
            ]),
        )
        .expect("insert a drawer with payload_id");
    let rows = storage
        .row_store()
        .query("drawers", None, &[], None, None)
        .expect("query drawers");
    rows.first().and_then(|row| row.values.get("payload_id").cloned())
}
