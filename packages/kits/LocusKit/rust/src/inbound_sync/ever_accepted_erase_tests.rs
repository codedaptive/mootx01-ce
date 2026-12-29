// codechi:test rit
use super::*;
use super::test_support::{assert_intact, assert_refused, expunged_row, fixture, key, Mark, ID, NOW};
use crate::drawer_store::DrawerStore;

#[test]
fn ever_accepted_erase_by_tombstone_is_refused_directly_and_inside_a_transaction() {
    for mark in [Mark::AuditAndBit, Mark::AuditOnly, Mark::BitOnly] {
        for in_transaction in [false, true] {
            let f = fixture(Some(mark));
            let label = format!("{mark:?} in_transaction={in_transaction}");
            let result = if in_transaction {
                let mut deleted = Ok(0);
                let outer = f.seam.transaction(IsolationLevel::Serializable, &mut |txn| {
                    deleted = txn.row_store().delete_sync("drawers", &key());
                    deleted.clone().map(|_| ())
                });
                outer.and(deleted)
            } else {
                f.seam.row_store().delete_sync("drawers", &key())
            };
            assert_refused(&label, result);
            assert_intact(&f, &label);
        }
    }
}

#[test]
fn ever_accepted_erase_by_an_expunged_row_is_refused() {
    for mark in [Mark::AuditAndBit, Mark::AuditOnly, Mark::BitOnly] {
        let f = fixture(Some(mark));
        let sent = expunged_row(&f);
        assert_refused(&format!("{mark:?}"), f.seam.row_store().upsert_sync("drawers", sent, &["id".to_string()]));
        assert_intact(&f, &format!("{mark:?}"));
    }
}

/// Each erase marker alone (`tombstonedAt` set with the state as stored, also
/// under another key case; the state tombstoned under the id's other letter
/// case) is refused, directly and inside a transaction, and the drawer stays
/// the only row with its id.
#[test]
fn ever_accepted_erase_by_each_marker_alone_is_refused() {
    for vector in ["tombstonedAt only", "tombstonedAt under another key case", "uppercase id, tombstoned state"] {
        for in_transaction in [false, true] {
            let f = fixture(Some(Mark::AuditAndBit));
            let stored = f.raw.row_store().query("drawers", Some(&key()), &[], Some(1), None).unwrap().remove(0);
            let mut sent = expunged_row(&f);
            match vector {
                "tombstonedAt only" => {
                    sent.insert("adjectiveBitmap".into(), stored.values["adjectiveBitmap"].clone());
                    sent.insert("tombstonedAt".into(), TypedValue::Timestamp(NOW + 500));
                }
                "tombstonedAt under another key case" => {
                    sent.insert("adjectiveBitmap".into(), stored.values["adjectiveBitmap"].clone());
                    sent.insert("TOMBSTONEDAT".into(), TypedValue::Timestamp(NOW + 500));
                }
                _ => { sent.insert("id".into(), TypedValue::Text(ID.to_uppercase())); }
            }
            let label = format!("{vector} in_transaction={in_transaction}");
            let result = if in_transaction {
                let mut written = Ok(());
                let outer = f.seam.transaction(IsolationLevel::Serializable, &mut |txn| {
                    written = txn.row_store().upsert_sync("drawers", sent.clone(), &["id".to_string()]).map(|_| ());
                    written.clone()
                });
                outer.and(written)
            } else {
                f.seam.row_store().upsert_sync("drawers", sent, &["id".to_string()]).map(|_| ())
            };
            assert_refused(&label, result);
            assert_intact(&f, &label);
            let spellings = crate::id_binding::text_id_spellings(ID).into_iter().map(TypedValue::Text).collect();
            assert_eq!(f.raw.row_store().count("drawers",
                Some(&StoragePredicate::In(Column::new("drawers", "id"), spellings))).unwrap(), 1, "{label}: no twin row");
        }
    }
}

#[test]
fn ever_accepted_erase_guard_applies_a_peer_erase_of_a_drawer_never_accepted() {
    let f = fixture(None);
    let sent = expunged_row(&f);
    f.seam.row_store().upsert_sync("drawers", sent, &["id".to_string()]).unwrap();
    let after = f.store.get_drawer(ID).unwrap().unwrap();
    assert_eq!(after.adjective_bitmap & 63, RowState::Tombstoned as i64, "the expunge lands");
    assert_eq!(f.seam.row_store().delete_sync("drawers", &key()).unwrap(), 1, "the tombstone lands");
    assert!(f.store.get_drawer(ID).unwrap().is_none());
}
