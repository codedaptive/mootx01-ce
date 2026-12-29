// codechi:test rit
//! A peer erase under either letter case, and each erase marker alone, is ledgered.

use locus_kit::adjectives::State;
use persistence_kit::*;

use super::support::{NOW, ID, Backend, estate, file, spellings, drawer_rows, sent_row, Path, PATHS, send, assert_every_path_refused, erase_marker, ledger_ids, Entry, delete_sync};

/// C: the erase is ledgered as sent; a later copy under the other letter case
/// is refused, lowercase then uppercase and the reverse, on both backends,
/// once the tombstoned row is deleted (so only the ledger can refuse).
#[test]
fn a_peer_erase_under_one_letter_case_refuses_a_copy_under_the_other() {
    let upper = ID.to_uppercase();
    for backend in [Backend::InMemory, Backend::Sqlite] {
        for (erased_as, sent_as) in [(ID, upper.as_str()), (upper.as_str(), ID)] {
            let label = format!("{backend:?} erased as {erased_as}, sent as {sent_as}");
            let e = estate(backend);
            file(&e, erased_as);
            let mut peer_copy = sent_row(e.raw.as_ref(), ID);
            send(&e.raw, Path::Upsert, "drawers", erase_marker(&peer_copy)).unwrap_or_else(|error| panic!("{label}: {error:?}"));
            assert_eq!(ledger_ids(e.raw.as_ref()), vec![erased_as.to_string()], "{label}: ledgered as sent");
            assert_eq!(delete_sync(&e.raw, Entry::Seam, ID).unwrap(), 1, "{label}: the tombstoned row deletes");
            peer_copy.insert("id".into(), TypedValue::Text(sent_as.to_string()));
            assert_every_path_refused(&e.raw, &label, &peer_copy);
            assert!(drawer_rows(e.raw.as_ref(), ID).is_empty(), "{label}: no row was written");
        }
    }
}

/// Each erase marker alone is ledgered: the state tombstoned with no
/// `tombstonedAt`, `tombstonedAt` set with the state left as filed, and
/// `tombstonedAt` sent under another letter case (`TombstonedAt`), on both
/// backends and every path; once the row is deleted the pre-erase copy is
/// refused by the ledger alone.
#[test]
fn each_erase_marker_alone_is_ledgered() {
    for backend in [Backend::InMemory, Backend::Sqlite] {
        for marker_form in ["state only", "tombstonedAt only", "TombstonedAt key"] {
            for path in PATHS {
                let label = format!("{backend:?} {marker_form} {path:?}");
                let e = estate(backend);
                file(&e, ID);
                let peer_copy = sent_row(e.raw.as_ref(), ID);
                let mut marker = peer_copy.clone();
                match marker_form {
                    "state only" => {
                        let adjective = match marker.get("adjectiveBitmap") { Some(TypedValue::Bitmap(b)) | Some(TypedValue::Int(b)) => *b, _ => 0 };
                        marker.insert("adjectiveBitmap".into(), TypedValue::Bitmap((adjective & !63) | State::Tombstoned.raw_value()));
                        marker.insert("tombstonedAt".into(), TypedValue::Null);
                    }
                    "tombstonedAt only" => { marker.insert("tombstonedAt".into(), TypedValue::Timestamp(NOW + 400)); }
                    _ => {
                        marker.remove("tombstonedAt");
                        marker.insert("TombstonedAt".into(), TypedValue::Timestamp(NOW + 400));
                    }
                }
                // An insert path needs the id unheld here; an upsert erases the held row.
                if matches!(path, Path::Insert | Path::InsertInTransaction | Path::InsertThroughCeiling) {
                    e.raw.row_store().delete("drawers", &StoragePredicate::In(Column::new("drawers", "id"), spellings(ID))).unwrap();
                }
                send(&e.raw, path, "drawers", marker).unwrap_or_else(|error| panic!("{label}: {error:?}"));
                assert_eq!(ledger_ids(e.raw.as_ref()), vec![ID.to_string()], "{label}: the erase is ledgered");
                assert_eq!(delete_sync(&e.raw, Entry::Seam, ID).unwrap(), 1, "{label}: the row deletes");
                assert_every_path_refused(&e.raw, &format!("{label} pre-erase copy after delete"), &peer_copy);
            }
        }
    }
}
