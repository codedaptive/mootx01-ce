// codechi:test rit
//! A peer's delete of a gone drawer that cannot be ledgered writes nothing.

use locus_kit::inbound_sync::ERASE_LEDGER_NO_ESTATE_REFUSAL;
use persistence_kit::*;

use super::support::{NOW, ID, LEDGER, Backend, estate, file, drawer_rows, ledger, minimal_on, minimal_drawer, ID2, ROUTES, delete_sync_by, every_spelling, tombstone_below_the_seam};

/// A peer's `delete_sync` of a gone drawer on an estate with no readable
/// `estate_uuid` cannot ledger it, so it is refused with
/// `ERASE_LEDGER_NO_ESTATE_REFUSAL`: the row stays, the ledger stays empty. A
/// delete of a live drawer there owes no entry, reads no estate, and deletes.
#[test]
fn a_peer_delete_of_a_gone_drawer_that_cannot_be_stamped_writes_nothing() {
    for backend in [Backend::InMemory, Backend::Sqlite] {
        for route in ROUTES {
            let label = format!("{backend:?} {route:?}");
            let e = estate(backend);
            file(&e, ID);
            file(&e, ID2);
            tombstone_below_the_seam(e.raw.as_ref(), ID);
            e.raw.row_store().delete("manifest",
                &StoragePredicate::Eq(Column::new("manifest", "key"), TypedValue::Text("estate_uuid".into()))).unwrap();
            let before = drawer_rows(e.raw.as_ref(), ID);
            match delete_sync_by(&e.raw, route, &every_spelling(&[ID])) {
                Err(StorageError::ConstraintViolation { detail }) => assert_eq!(detail, ERASE_LEDGER_NO_ESTATE_REFUSAL, "{label}"),
                other => panic!("{label}: expected the unstampable-erase refusal, got {other:?}"),
            }
            assert_eq!(drawer_rows(e.raw.as_ref(), ID), before, "{label}: the tombstoned row is still present");
            assert!(ledger(e.raw.as_ref()).is_empty(), "{label}: nothing ledgered");
            assert_eq!(delete_sync_by(&e.raw, route, &every_spelling(&[ID2])).unwrap_or_else(|error| panic!("{label}: {error:?}")),
                1, "{label}: a live drawer still deletes");
        }
    }
}

/// A gone row whose stored id is neither text nor a `Uuid` cannot be
/// ledgered, so a peer's `delete_sync` of it is refused with the same type
/// mismatch an erase marker gets, and the row stays (InMemory: SQLite's TEXT
/// column stores such an id as text).
#[test]
fn a_peer_delete_of_a_gone_drawer_with_an_unledgerable_id_is_refused() {
    for route in ROUTES {
        let m = minimal_on(Backend::InMemory, true);
        let mut gone = minimal_drawer("", Some(NOW));
        gone.insert("id".into(), TypedValue::Int(7));
        m.raw.row_store().insert("drawers", gone).unwrap();
        let predicate = StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Int(7));
        match delete_sync_by(&m.raw, route, &predicate) {
            Err(StorageError::TypeMismatch { column, expected, actual }) => {
                assert_eq!(column, "id", "{route:?}");
                assert_eq!(expected, ColumnType::Text, "{route:?}");
                assert_eq!(actual, TypedValue::Int(7).type_description(), "{route:?}");
            }
            other => panic!("{route:?}: expected a type mismatch, got {other:?}"),
        }
        assert_eq!(m.raw.row_store().count("drawers", None).unwrap(), 1, "{route:?}: the row stays");
        assert_eq!(m.raw.row_store().count(LEDGER, None).unwrap(), 0, "{route:?}: nothing ledgered");
    }
}
