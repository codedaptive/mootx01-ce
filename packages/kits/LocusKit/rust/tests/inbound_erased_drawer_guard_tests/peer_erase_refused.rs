// codechi:test rit
//! A peer erase that is refused or cannot be ledgered writes nothing.

use std::collections::BTreeMap;

use locus_kit::adjectives::State;
use locus_kit::drawer_operational::DrawerFeatureFlags;
use locus_kit::inbound_sync::{ERASE_LEDGER_NO_ESTATE_REFUSAL, EVER_ACCEPTED_ERASE_REFUSAL};
use persistence_kit::*;

use super::support::{NOW, ID, LEDGER, Backend, estate, file, spellings, drawer_rows, ledger, sent_row, PATHS, send, erase_marker, minimal_on, minimal_drawer};

/// D (control): an erase S-3 refuses (a drawer ever accepted, by bit 31 or by
/// its accepted state) writes no ledger entry and leaves the row as it was.
#[test]
fn an_s3_refused_peer_erase_writes_no_ledger_entry() {
    for backend in [Backend::InMemory, Backend::Sqlite] {
        for mark in ["bit 31", "accepted state"] {
            let e = estate(backend);
            file(&e, ID);
            let held = sent_row(e.raw.as_ref(), ID);
            let update = match mark {
                "bit 31" => {
                    let op = match held.get("operationalBitmap") { Some(TypedValue::Bitmap(b)) | Some(TypedValue::Int(b)) => *b, _ => 0 };
                    ("operationalBitmap".to_string(), TypedValue::Bitmap(op | DrawerFeatureFlags::EVER_ACCEPTED))
                }
                _ => {
                    let adj = match held.get("adjectiveBitmap") { Some(TypedValue::Bitmap(b)) | Some(TypedValue::Int(b)) => *b, _ => 0 };
                    ("adjectiveBitmap".to_string(), TypedValue::Bitmap((adj & !63) | State::Accepted.raw_value()))
                }
            };
            e.raw.row_store().update("drawers", BTreeMap::from([update]),
                &StoragePredicate::In(Column::new("drawers", "id"), spellings(ID))).unwrap();
            let before = drawer_rows(e.raw.as_ref(), ID);
            let marker = erase_marker(&sent_row(e.raw.as_ref(), ID));
            for path in PATHS {
                let label = format!("{backend:?} {mark} {path:?}");
                match send(&e.raw, path, "drawers", marker.clone()) {
                    Err(StorageError::ConstraintViolation { detail }) => assert_eq!(detail, EVER_ACCEPTED_ERASE_REFUSAL, "{label}"),
                    other => panic!("{label}: expected the S-3 refusal, got {other:?}"),
                }
                assert!(ledger(e.raw.as_ref()).is_empty(), "{label}: no ledger entry");
                assert_eq!(drawer_rows(e.raw.as_ref(), ID), before, "{label}: the row is untouched");
            }
        }
    }
}

/// A peer's erase marker whose id is neither text nor a `Uuid` cannot be
/// ledgered, so it is refused with a type mismatch and nothing is written.
#[test]
fn a_peer_erase_with_an_unledgerable_id_is_refused() {
    for backend in [Backend::InMemory, Backend::Sqlite] {
        for path in PATHS {
            let m = minimal_on(backend, true);
            let mut marker = minimal_drawer("", Some(NOW));
            marker.insert("id".into(), TypedValue::Int(7));
            match send(&m.raw, path, "drawers", marker) {
                Err(StorageError::TypeMismatch { column, expected, actual }) => {
                    assert_eq!(column, "id", "{backend:?} {path:?}");
                    assert_eq!(expected, ColumnType::Text, "{backend:?} {path:?}");
                    assert_eq!(actual, TypedValue::Int(7).type_description(), "{backend:?} {path:?}: names the type sent");
                }
                other => panic!("{backend:?} {path:?}: expected a type mismatch, got {other:?}"),
            }
            assert_eq!(m.raw.row_store().count("drawers", None).unwrap(), 0, "{backend:?} {path:?}: nothing written");
            assert_eq!(m.raw.row_store().count(LEDGER, None).unwrap(), 0, "{backend:?} {path:?}: nothing ledgered");
        }
    }
}

/// A peer's erase on an estate whose ledger exists but whose `estate_uuid`
/// cannot be read (so the estate clock cannot stamp the entry) is refused with
/// `ERASE_LEDGER_NO_ESTATE_REFUSAL` before anything is written: the drawers
/// row is as it was and the ledger is empty, on both backends and every path.
#[test]
fn a_peer_erase_that_cannot_be_stamped_writes_nothing() {
    for backend in [Backend::InMemory, Backend::Sqlite] {
        for path in PATHS {
            let label = format!("{backend:?} {path:?}");
            let e = estate(backend);
            file(&e, ID);
            let peer_copy = sent_row(e.raw.as_ref(), ID);
            e.raw.row_store().delete("manifest",
                &StoragePredicate::Eq(Column::new("manifest", "key"), TypedValue::Text("estate_uuid".into()))).unwrap();
            let before = drawer_rows(e.raw.as_ref(), ID);
            match send(&e.raw, path, "drawers", erase_marker(&peer_copy)) {
                Err(StorageError::ConstraintViolation { detail }) => assert_eq!(detail, ERASE_LEDGER_NO_ESTATE_REFUSAL, "{label}"),
                other => panic!("{label}: expected the unstampable-erase refusal, got {other:?}"),
            }
            assert_eq!(drawer_rows(e.raw.as_ref(), ID), before, "{label}: the drawers row is untouched");
            assert!(ledger(e.raw.as_ref()).is_empty(), "{label}: nothing ledgered");
        }
    }
}
