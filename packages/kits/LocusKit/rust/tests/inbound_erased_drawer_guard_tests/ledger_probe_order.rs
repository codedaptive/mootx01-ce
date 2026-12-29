// codechi:test rit
//! The ledger probe runs before the transaction, and a failed probe writes nothing.

use std::collections::BTreeMap;
use std::sync::Arc;

use persistence_kit::*;

use super::support::{NOW, PROBE_PATHS, send, probe, minimal_row, by_id, Through, THROUGH, wrapper, delete_through};

/// G4. A caller's block, a direct drawer write and a direct tombstone each ask
/// for the ledger before the transaction opens, never inside it.
#[test]
fn the_ledger_probe_runs_before_the_transaction() {
    let probed = "table_exists erasure_ledger".to_string();
    for path in PROBE_PATHS {
        let p = probe(true, Vec::new(), None);
        let raw: Arc<dyn Storage> = p.clone();
        send(&raw, path, "drawers", minimal_row("live", "a live drawer", None)).unwrap();
        assert_eq!(p.calls(), vec![probed.clone(), "begin".to_string(), "end".to_string()], "{path:?}");
    }
    for through in THROUGH {
        let p = probe(true, Vec::new(), None);
        let raw: Arc<dyn Storage> = p.clone();
        // A live row: its tombstone owes no ledger entry, so the minimal
        // schema's missing manifest is never read.
        p.inner.row_store().insert("drawers", minimal_row("live", "a live drawer", None)).unwrap();
        assert_eq!(delete_through(&raw, through, "drawers", &by_id("live")), Ok(1), "{through:?}");
        assert_eq!(p.calls(),
            vec![probed.clone(), "begin".to_string(), "delete_sync drawers".to_string(), "end".to_string()], "{through:?}");
    }
}

/// G4. A probe that fails refuses a drawer write and a drawer tombstone with its
/// error, nothing written or deleted (and directly, no transaction opened); a
/// write to another table does not read the ledger and still lands.
#[test]
fn a_failed_ledger_probe_refuses_the_write_with_nothing_written() {
    let probe_error = StorageError::BackendError { underlying: "catalog probe failed".into() };
    for path in PROBE_PATHS {
        let p = probe(true, Vec::new(), Some(probe_error.clone()));
        let raw: Arc<dyn Storage> = p.clone();
        assert_eq!(send(&raw, path, "drawers", minimal_row("live", "a live drawer", None)), Err(probe_error.clone()), "{path:?}");
        assert_eq!(p.inner.row_store().count("drawers", None).unwrap(), 0, "{path:?}: nothing written");
        send(&raw, path, "notes", BTreeMap::from([
            ("id".to_string(), TypedValue::Text("n".into())),
            ("body".to_string(), TypedValue::Text("a note".into())),
        ])).unwrap_or_else(|error| panic!("{path:?}: notes: {error:?}"));
    }
    for through in THROUGH {
        let p = probe(true, Vec::new(), Some(probe_error.clone()));
        let raw: Arc<dyn Storage> = p.clone();
        p.inner.row_store().insert("drawers", minimal_row("gone", "", Some(NOW))).unwrap();
        assert_eq!(delete_through(&raw, through, "drawers", &by_id("gone")), Err(probe_error.clone()), "{through:?}");
        assert_eq!(p.inner.row_store().count("drawers", None).unwrap(), 1, "{through:?}: the row stays");
        assert!(!p.calls().contains(&"delete_sync drawers".to_string()), "{through:?}: no delete reached the base");
        if matches!(through, Through::Seam | Through::Ceiling) {
            assert!(!p.calls().contains(&"begin".to_string()), "{through:?}: no transaction opened");
        }
    }
}

/// G4. Inside one caller's block whose probe failed, through the seam and
/// through the ceiling: the block's drawer write and drawer tombstone are each
/// refused with the probe's error, the block catches both and writes a note,
/// and the block commits: the note is present, no drawer row was written and
/// the gone row stays.
#[test]
fn a_failed_ledger_probe_in_a_callers_block_refuses_only_its_drawer_writes() {
    let probe_error = StorageError::BackendError { underlying: "catalog probe failed".into() };
    let key = ["id".to_string()];
    for through in [Through::SeamInTransaction, Through::CeilingInTransaction] {
        let p = probe(true, Vec::new(), Some(probe_error.clone()));
        let raw: Arc<dyn Storage> = p.clone();
        p.inner.row_store().insert("drawers", minimal_row("gone", "", Some(NOW))).unwrap();
        let (mut written, mut deleted, mut noted) = (Ok(()), Ok(0), Err(probe_error.clone()));
        wrapper(&raw, through).transaction(IsolationLevel::Serializable, &mut |txn| {
            let rows = txn.row_store();
            written = rows.upsert_sync("drawers", minimal_row("live", "a live drawer", None), &key).map(|_| ());
            deleted = rows.delete_sync("drawers", &by_id("gone"));
            noted = rows.upsert_sync("notes", BTreeMap::from([
                ("id".to_string(), TypedValue::Text("n".into())),
                ("body".to_string(), TypedValue::Text("a note".into())),
            ]), &key).map(|_| ());
            noted.clone()
        }).unwrap_or_else(|error| panic!("{through:?}: the caller's block commits: {error:?}"));
        assert_eq!(written, Err(probe_error.clone()), "{through:?}: the drawer write is refused with the probe's error");
        assert_eq!(deleted, Err(probe_error.clone()), "{through:?}: the tombstone is refused with the probe's error");
        assert_eq!(noted, Ok(()), "{through:?}: the note write in the same block lands");
        assert_eq!(p.inner.row_store().count("notes", None).unwrap(), 1, "{through:?}: the note is committed");
        assert_eq!(p.inner.row_store().count("drawers", Some(&by_id("live"))).unwrap(), 0, "{through:?}: no drawer written");
        assert_eq!(p.inner.row_store().count("drawers", None).unwrap(), 1, "{through:?}: the gone row stays");
        assert!(!p.calls().contains(&"delete_sync drawers".to_string()), "{through:?}: no delete reached the base");
    }
}

/// G6. A tombstone with no local match still reaches the base.
#[test]
fn ceiling_forwards_a_tombstone_that_matches_no_local_row() {
    for through in [Through::Ceiling, Through::CeilingInTransaction] {
        let p = probe(true, vec![], None);
        let raw: Arc<dyn Storage> = p.clone();
        let predicate = StoragePredicate::Eq(Column::new("notes", "id"), TypedValue::Text("absent".into()));
        assert_eq!(delete_through(&raw, through, "notes", &predicate), Ok(0), "{through:?}: no row matched");
        assert!(p.calls().contains(&"delete_sync notes".to_string()), "{through:?}: the base receives the tombstone");
    }
}
