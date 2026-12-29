// codechi:test rit
//! An id the ledger already holds is not recorded again.

use std::collections::BTreeMap;

use locus_kit::inbound_sync::ERASED_DRAWER_WRITE_REFUSAL;
use persistence_kit::*;

use super::support::{ID, LEDGER, Backend, estate, file, drawer_rows, sent_row, PATHS, send, erase_marker, ledger_ids, ROUTES, delete_sync_by, every_spelling, tombstone_below_the_seam};

// An id the ledger already holds is not recorded again (R-7)

/// Record `drawer_id` in the ledger below the seam, as an earlier erase left it.
fn ledger_below_the_seam(raw: &dyn Storage, drawer_id: &str) {
    raw.row_store().insert(LEDGER, BTreeMap::from([
        ("drawer_id".to_string(), TypedValue::Text(drawer_id.to_string())),
        ("erased_hlc".to_string(), TypedValue::Hlc(substrate_types::hlc::HLC::new(1, 0, 1))),
    ])).unwrap();
}

/// A gone drawer the ledger already holds under its other letter case: a
/// peer's `delete_sync` deletes the row and adds no entry, so the ledger
/// keeps exactly the one spelling it held.
#[test]
fn a_peer_delete_of_a_drawer_ledgered_under_the_other_spelling_adds_no_entry() {
    let upper = ID.to_uppercase();
    for backend in [Backend::InMemory, Backend::Sqlite] {
        for route in ROUTES {
            let label = format!("{backend:?} {route:?}");
            let e = estate(backend);
            file(&e, ID);
            tombstone_below_the_seam(e.raw.as_ref(), ID);
            ledger_below_the_seam(e.raw.as_ref(), &upper);
            assert_eq!(delete_sync_by(&e.raw, route, &every_spelling(&[ID])).unwrap_or_else(|error| panic!("{label}: {error:?}")),
                1, "{label}: the row deletes");
            assert_eq!(ledger_ids(e.raw.as_ref()), vec![upper.clone()], "{label}: no second spelling recorded");
        }
    }
}

/// The same delete on an estate with no readable `estate_uuid`: the drawer
/// owes no entry, so no estate is read and the delete stands rather than
/// being refused with `ERASE_LEDGER_NO_ESTATE_REFUSAL`.
#[test]
fn a_peer_delete_of_an_already_ledgered_drawer_reads_no_estate() {
    let upper = ID.to_uppercase();
    for backend in [Backend::InMemory, Backend::Sqlite] {
        for route in ROUTES {
            let label = format!("{backend:?} {route:?}");
            let e = estate(backend);
            file(&e, ID);
            tombstone_below_the_seam(e.raw.as_ref(), ID);
            ledger_below_the_seam(e.raw.as_ref(), &upper);
            e.raw.row_store().delete("manifest",
                &StoragePredicate::Eq(Column::new("manifest", "key"), TypedValue::Text("estate_uuid".into()))).unwrap();
            assert_eq!(delete_sync_by(&e.raw, route, &every_spelling(&[ID])).unwrap_or_else(|error| panic!("{label}: {error:?}")),
                1, "{label}: the row deletes");
            assert!(drawer_rows(e.raw.as_ref(), ID).is_empty(), "{label}: the row is gone");
            assert_eq!(ledger_ids(e.raw.as_ref()), vec![upper.clone()], "{label}: the ledger is unchanged");
        }
    }
}

/// The write path: an erase marker for a drawer the ledger holds under the
/// other letter case is refused as a write to an erased drawer, on an estate
/// with no readable `estate_uuid` too, and the ledger keeps its one entry.
#[test]
fn an_erase_marker_for_a_drawer_ledgered_under_the_other_spelling_is_refused_unrecorded() {
    let upper = ID.to_uppercase();
    for backend in [Backend::InMemory, Backend::Sqlite] {
        for drop_estate in [false, true] {
            let e = estate(backend);
            file(&e, ID);
            let marker = erase_marker(&sent_row(e.raw.as_ref(), ID));
            ledger_below_the_seam(e.raw.as_ref(), &upper);
            if drop_estate {
                e.raw.row_store().delete("manifest",
                    &StoragePredicate::Eq(Column::new("manifest", "key"), TypedValue::Text("estate_uuid".into()))).unwrap();
            }
            let label = format!("{backend:?} no estate: {drop_estate}");
            for path in PATHS {
                match send(&e.raw, path, "drawers", marker.clone()) {
                    Err(StorageError::ConstraintViolation { detail }) =>
                        assert_eq!(detail, ERASED_DRAWER_WRITE_REFUSAL, "{label} {path:?}"),
                    other => panic!("{label} {path:?}: expected the erased-drawer refusal, got {other:?}"),
                }
            }
            assert_eq!(ledger_ids(e.raw.as_ref()), vec![upper.clone()], "{label}: the ledger is unchanged");
        }
    }
}
