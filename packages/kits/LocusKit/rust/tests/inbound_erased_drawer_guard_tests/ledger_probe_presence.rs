// codechi:test rit
//! The ledger's presence is probed, never read from error text.

use std::collections::BTreeMap;
use std::sync::Arc;

use persistence_kit::*;

use super::support::{NOW, LEDGER, PROBE_PATHS, send, assert_refused, Probe, probe, minimal_row, by_id, THROUGH, delete_through};

/// A typed refusal no text matcher knows: the shape an undeclared table takes
/// once PersistenceKit refuses row ops on one.
fn undeclared_ledger() -> StorageError { StorageError::InvalidQuery { detail: format!("undeclared table: {LEDGER}") } }

/// InMemory's own absent-table text, raised on a storage that has the table.
fn looks_absent() -> StorageError { StorageError::InvalidQuery { detail: format!("query: table {LEDGER} not found") } }

/// A row in the base's `erasure_ledger` for a drawer the gates never write,
/// so "the ledger is unchanged" compares against a non-empty ledger.
fn seed_ledger(p: &Probe) {
    p.inner.row_store().insert(LEDGER, BTreeMap::from([
        ("drawer_id".to_string(), TypedValue::Text("another".into())),
        ("erased_hlc".to_string(), TypedValue::Text("1".into())),
    ])).unwrap();
}

// The ledger's presence is probed, never read from error text (settled rule S-205)

/// G1. No `erasure_ledger`, and its query a typed refusal no text matcher knows:
/// a drawer write is admitted on every path, an erase marker stands with no
/// entry, a peer's tombstone of a gone row deletes it, and the tombstone check
/// still refuses a write to a gone row.
#[test]
fn an_absent_ledger_is_tolerated_whatever_its_query_error() {
    for path in PROBE_PATHS {
        let p = probe(false, vec![(LEDGER.into(), undeclared_ledger())], None);
        let raw: Arc<dyn Storage> = p.clone();
        send(&raw, path, "drawers", minimal_row("live", "a live drawer", None))
            .unwrap_or_else(|error| panic!("{path:?}: live drawer: {error:?}"));
        send(&raw, path, "drawers", minimal_row("erased", "", Some(NOW)))
            .unwrap_or_else(|error| panic!("{path:?}: erase marker: {error:?}"));
        assert_eq!(p.inner.row_store().count("drawers", None).unwrap(), 2, "{path:?}: both written");
        p.inner.row_store().insert("drawers", minimal_row("gone-held", "", Some(NOW))).unwrap();
        assert_refused(&format!("{path:?}: tombstoned row"),
            send(&raw, path, "drawers", minimal_row("gone-held", "resurrected", None)));
    }
    for through in THROUGH {
        let p = probe(false, vec![(LEDGER.into(), undeclared_ledger())], None);
        let raw: Arc<dyn Storage> = p.clone();
        p.inner.row_store().insert("drawers", minimal_row("gone", "", Some(NOW))).unwrap();
        assert_eq!(delete_through(&raw, through, "drawers", &by_id("gone")), Ok(1), "{through:?}: the tombstone deletes");
    }
}

/// G2. `erasure_ledger` present, and its query failing with the absent-table
/// text: a drawer write and a tombstone of a gone row are refused with that
/// error, nothing written or deleted, and the ledger's rows unchanged.
#[test]
fn a_present_ledger_read_error_that_looks_like_absence_propagates() {
    for path in PROBE_PATHS {
        let p = probe(true, vec![(LEDGER.into(), looks_absent())], None);
        let raw: Arc<dyn Storage> = p.clone();
        seed_ledger(&p);
        assert_eq!(send(&raw, path, "drawers", minimal_row("live", "a live drawer", None)), Err(looks_absent()), "{path:?}");
        assert_eq!(p.inner.row_store().count("drawers", None).unwrap(), 0, "{path:?}: nothing written");
        assert_eq!(p.inner.row_store().count(LEDGER, None).unwrap(), 1, "{path:?}: the ledger is unchanged");
    }
    for through in THROUGH {
        let p = probe(true, vec![(LEDGER.into(), looks_absent())], None);
        let raw: Arc<dyn Storage> = p.clone();
        seed_ledger(&p);
        p.inner.row_store().insert("drawers", minimal_row("gone", "", Some(NOW))).unwrap();
        assert_eq!(delete_through(&raw, through, "drawers", &by_id("gone")), Err(looks_absent()), "{through:?}");
        assert_eq!(p.inner.row_store().count("drawers", None).unwrap(), 1, "{through:?}: the gone row stays");
        assert_eq!(p.inner.row_store().count(LEDGER, None).unwrap(), 1, "{through:?}: the ledger is unchanged");
    }
}

/// G3. `erasure_ledger` present and holding the id: R-7 refuses, and the
/// presence was probed first.
#[test]
fn a_ledgered_id_is_refused_through_the_presence_probe() {
    for path in PROBE_PATHS {
        let p = probe(true, Vec::new(), None);
        let raw: Arc<dyn Storage> = p.clone();
        p.inner.row_store().insert(LEDGER, BTreeMap::from([
            ("drawer_id".to_string(), TypedValue::Text("erased".into())),
            ("erased_hlc".to_string(), TypedValue::Text("1".into())),
        ])).unwrap();
        assert_refused(&format!("{path:?}"), send(&raw, path, "drawers", minimal_row("erased", "a pre-erase copy", None)));
        assert_eq!(p.inner.row_store().count("drawers", None).unwrap(), 0, "{path:?}: nothing written");
        assert_eq!(p.calls().first().map(String::as_str), Some("table_exists erasure_ledger"), "{path:?}: probed first");
    }
}
