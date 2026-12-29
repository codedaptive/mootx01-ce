// codechi:test rit
//! A peer's delete_sync of a gone drawer is ledgered; a live drawer's is not.

use persistence_kit::*;

use super::support::{ID, Backend, estate, file, drawer_rows, ledger, sent_row, Path, send, assert_every_path_refused, ledger_ids, ID2, ROUTES, delete_sync_by, every_spelling, tombstone_below_the_seam};

/// A third never-accepted drawer, its id with hex letters.
const ID3: &str = "d2d2d2d2-e3f4-4a5b-9c6d-d2d2d2d2d2d2";

// A peer's delete_sync of a gone drawer is ledgered (R-7)

/// B1: a drawer tombstoned with an empty ledger; a peer's `delete_sync`
/// through every route, on both backends, ledgers its id in the delete's
/// transaction and removes the row; the pre-erase copy is then refused by the
/// ledger alone and no drawers row comes back.
#[test]
fn a_peer_delete_of_a_drawer_tombstoned_before_ledgering_is_ledgered() {
    for backend in [Backend::InMemory, Backend::Sqlite] {
        for route in ROUTES {
            let label = format!("{backend:?} {route:?}");
            let e = estate(backend);
            file(&e, ID);
            let peer_copy = sent_row(e.raw.as_ref(), ID);
            tombstone_below_the_seam(e.raw.as_ref(), ID);
            assert!(ledger(e.raw.as_ref()).is_empty(), "{label}: the tombstone has no ledger entry");
            assert_eq!(delete_sync_by(&e.raw, route, &every_spelling(&[ID])).unwrap_or_else(|error| panic!("{label}: {error:?}")),
                1, "{label}: the peer's tombstone deletes the row");
            assert_eq!(ledger_ids(e.raw.as_ref()), vec![ID.to_string()], "{label}: the gone drawer is ledgered");
            assert!(drawer_rows(e.raw.as_ref(), ID).is_empty(), "{label}: the row is gone");
            assert_every_path_refused(&e.raw, &format!("{label} pre-erase copy after delete"), &peer_copy);
            assert!(drawer_rows(e.raw.as_ref(), ID).is_empty(), "{label}: no row was written");
        }
    }
}

/// Control: a peer's `delete_sync` of a live drawer deletes the row and
/// ledgers nothing (a delete is not an erase), so a later copy writes.
#[test]
fn a_peer_delete_of_a_live_drawer_is_not_ledgered() {
    for backend in [Backend::InMemory, Backend::Sqlite] {
        for route in ROUTES {
            let label = format!("{backend:?} {route:?}");
            let e = estate(backend);
            file(&e, ID);
            let peer_copy = sent_row(e.raw.as_ref(), ID);
            assert_eq!(delete_sync_by(&e.raw, route, &every_spelling(&[ID])).unwrap_or_else(|error| panic!("{label}: {error:?}")),
                1, "{label}: the live row deletes");
            assert!(drawer_rows(e.raw.as_ref(), ID).is_empty(), "{label}: the row is gone");
            assert!(ledger(e.raw.as_ref()).is_empty(), "{label}: nothing ledgered");
            send(&e.raw, Path::Upsert, "drawers", peer_copy).unwrap_or_else(|error| panic!("{label}: a copy writes: {error:?}"));
        }
    }
}

/// A delete predicate that matches gone and live drawers together ledgers
/// only the gone ids, and deletes every match.
#[test]
fn a_peer_delete_of_gone_and_live_drawers_ledgers_only_the_gone() {
    for backend in [Backend::InMemory, Backend::Sqlite] {
        for route in ROUTES {
            let label = format!("{backend:?} {route:?}");
            let e = estate(backend);
            for id in [ID, ID2, ID3] { file(&e, id); }
            tombstone_below_the_seam(e.raw.as_ref(), ID);
            tombstone_below_the_seam(e.raw.as_ref(), ID3);
            assert_eq!(delete_sync_by(&e.raw, route, &every_spelling(&[ID, ID2, ID3]))
                .unwrap_or_else(|error| panic!("{label}: {error:?}")), 3, "{label}: every match deletes");
            let mut ids = ledger_ids(e.raw.as_ref());
            ids.sort();
            assert_eq!(ids, vec![ID3.to_string(), ID.to_string()], "{label}: only the gone ids are ledgered");
            for id in [ID, ID2, ID3] { assert!(drawer_rows(e.raw.as_ref(), id).is_empty(), "{label}: {id} is gone"); }
        }
    }
}

/// A delete predicate that names the id in one spelling only (`Eq`) ledgers
/// the gone row it matches, on both backends.
#[test]
fn a_single_spelling_peer_delete_of_a_gone_drawer_is_ledgered() {
    for backend in [Backend::InMemory, Backend::Sqlite] {
        for route in ROUTES {
            let label = format!("{backend:?} {route:?}");
            let e = estate(backend);
            file(&e, ID);
            tombstone_below_the_seam(e.raw.as_ref(), ID);
            let predicate = StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(ID.into()));
            assert_eq!(delete_sync_by(&e.raw, route, &predicate).unwrap_or_else(|error| panic!("{label}: {error:?}")), 1, "{label}");
            assert_eq!(ledger_ids(e.raw.as_ref()), vec![ID.to_string()], "{label}: ledgered");
        }
    }
}
