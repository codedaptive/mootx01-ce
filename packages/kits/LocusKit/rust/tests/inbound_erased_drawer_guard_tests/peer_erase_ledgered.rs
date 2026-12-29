// codechi:test rit
//! A peer's applied erase is ledgered, whether upserted, inserted or under a UUID id.

use persistence_kit::*;
use uuid::Uuid;

use super::support::{ID, Backend, estate, file, spellings, drawer_rows, ledger, sent_row, tombstoned, Path, send, assert_refused, assert_every_path_refused, erase_marker, ledger_ids, Entry, delete_sync};

/// The upsert paths reached by the entry under test.
fn upserts(entry: Entry) -> [Path; 2] {
    match entry {
        Entry::Seam => [Path::Upsert, Path::UpsertInTransaction],
        Entry::Ceiling => [Path::UpsertThroughCeiling, Path::UpsertThroughCeiling],
    }
}

/// The insert paths reached by the entry under test.
fn inserts(entry: Entry) -> [Path; 2] {
    match entry {
        Entry::Seam => [Path::Insert, Path::InsertInTransaction],
        Entry::Ceiling => [Path::InsertThroughCeiling, Path::InsertThroughCeiling],
    }
}

// A peer's applied erase is ledgered (R-7)

/// A: a peer's erase marker for a live, never-accepted drawer, applied by
/// upsert, ledgers the id in the write's transaction; a later peer
/// `delete_sync` removes the tombstoned row; a third peer's pre-erase copy is
/// then refused by the ledger alone and no drawers row comes back.
#[test]
fn a_peer_erase_applied_by_upsert_is_ledgered_and_outlives_the_row() {
    for backend in [Backend::InMemory, Backend::Sqlite] {
        for entry in [Entry::Seam, Entry::Ceiling] {
            for path in upserts(entry) {
                let label = format!("{backend:?} {entry:?} {path:?}");
                let e = estate(backend);
                file(&e, ID);
                let peer_copy = sent_row(e.raw.as_ref(), ID);
                send(&e.raw, path, "drawers", erase_marker(&peer_copy)).unwrap_or_else(|error| panic!("{label}: {error:?}"));
                assert!(tombstoned(&sent_row(e.raw.as_ref(), ID)), "{label}: the erase applied");
                assert_eq!(ledger_ids(e.raw.as_ref()), vec![ID.to_string()], "{label}: the erase is ledgered");
                assert_eq!(delete_sync(&e.raw, entry, ID).unwrap(), 1, "{label}: the peer's tombstone deletes the row");
                assert!(drawer_rows(e.raw.as_ref(), ID).is_empty(), "{label}: the row is gone");
                assert_every_path_refused(&e.raw, &format!("{label} pre-erase copy after delete"), &peer_copy);
                assert!(drawer_rows(e.raw.as_ref(), ID).is_empty(), "{label}: no row was written");
            }
        }
    }
}

/// B: an erase marker that arrives by insert for an id with no local row is
/// stored and ledgered; once its row is deleted, a content insert for the id
/// is refused.
#[test]
fn a_peer_erase_inserted_for_an_unheld_id_is_ledgered() {
    for backend in [Backend::InMemory, Backend::Sqlite] {
        for entry in [Entry::Seam, Entry::Ceiling] {
            for path in inserts(entry) {
                let label = format!("{backend:?} {entry:?} {path:?}");
                let e = estate(backend);
                file(&e, ID);
                let peer_copy = sent_row(e.raw.as_ref(), ID);
                e.raw.row_store().delete("drawers", &StoragePredicate::In(Column::new("drawers", "id"), spellings(ID))).unwrap();
                assert!(ledger(e.raw.as_ref()).is_empty() && drawer_rows(e.raw.as_ref(), ID).is_empty(), "{label}: unheld");
                send(&e.raw, path, "drawers", erase_marker(&peer_copy)).unwrap_or_else(|error| panic!("{label}: {error:?}"));
                assert_eq!(ledger_ids(e.raw.as_ref()), vec![ID.to_string()], "{label}: the erase is ledgered");
                assert_eq!(delete_sync(&e.raw, entry, ID).unwrap(), 1, "{label}: the tombstoned row deletes");
                for insert in inserts(entry) {
                    assert_refused(&format!("{label} then {insert:?}"), send(&e.raw, insert, "drawers", peer_copy.clone()));
                }
                assert_every_path_refused(&e.raw, &format!("{label} content after delete"), &peer_copy);
                assert!(drawer_rows(e.raw.as_ref(), ID).is_empty(), "{label}: no row was written");
            }
        }
    }
}

/// A peer's erase marker that sends its id as a `Uuid` value is ledgered under
/// the text the storage binds a `Uuid` as (uppercase), and a later text copy
/// in either letter case is refused.
#[test]
fn a_peer_erase_with_a_uuid_id_is_ledgered_as_its_text() {
    for backend in [Backend::InMemory, Backend::Sqlite] {
        let e = estate(backend);
        file(&e, ID);
        let peer_copy = sent_row(e.raw.as_ref(), ID);
        e.raw.row_store().delete("drawers", &StoragePredicate::In(Column::new("drawers", "id"), spellings(ID))).unwrap();
        let mut marker = erase_marker(&peer_copy);
        marker.insert("id".into(), TypedValue::Uuid(Uuid::parse_str(ID).unwrap()));
        send(&e.raw, Path::Insert, "drawers", marker).unwrap_or_else(|error| panic!("{backend:?}: {error:?}"));
        assert_eq!(ledger_ids(e.raw.as_ref()), vec![ID.to_uppercase()], "{backend:?}: ledgered as uppercase text");
        assert_eq!(delete_sync(&e.raw, Entry::Seam, ID).unwrap(), 1, "{backend:?}: the tombstoned row deletes");
        for spelling in [ID.to_string(), ID.to_uppercase()] {
            let mut copy = peer_copy.clone();
            copy.insert("id".into(), TypedValue::Text(spelling.clone()));
            assert_every_path_refused(&e.raw, &format!("{backend:?} sent as {spelling}"), &copy);
        }
    }
}
