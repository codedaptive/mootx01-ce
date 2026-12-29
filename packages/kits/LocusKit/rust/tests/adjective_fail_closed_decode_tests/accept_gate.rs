// codechi:test rit
//! The S-1 accept gate over every trust raw of the 6-bit field.

use std::collections::BTreeMap;
use std::sync::Arc;

use locus_kit::adjectives::State;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::error::LocusKitError;
use locus_kit::estate::Estate;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::{CaptureFrame, MutationKind};
use persistence_kit::*;

use crate::scratch::ScratchDir;

use super::support::NOW;

// --- S-1 accept gate: admits Canonical, Derived and Proposed trust. Every other
// raw in the 6-bit field is refused with one message, declared or not. ---

/// A scratch estate, with the SQLite store and its storage handle. The estate
/// and storage hold connections, so they are declared before `_scratch`; fields
/// drop in declaration order, closing the connections before the directory goes.
struct Fixture {
    estate: Estate,
    storage: Arc<dyn Storage>,
    _scratch: ScratchDir,
}

fn fixture() -> Fixture {
    let scratch = ScratchDir::new("adjective_fail_closed");
    let db_path = scratch.file("adjective_fail_closed.sqlite");
    let store = Arc::new(SqliteDrawerStore::from_path(&db_path, NOW, None, 5.0).expect("sqlite store"));
    let estate = Estate::create(store.clone() as Arc<dyn DrawerStore>, OwnerCredentials::new("test-owner"), None)
        .expect("estate");
    let storage = store.storage().expect("storage");
    Fixture { estate, storage, _scratch: scratch }
}

/// Captures one drawer in the fixture's estate and returns its id.
fn capture(f: &Fixture, content: &str) -> String {
    f.estate
        .capture(
            CaptureFrame::new(content, CaptureChannel::Typed, "fail-closed", LatticeAnchor::udc("004"), "test-agent", "test-v1"),
            NOW,
        )
        .expect("capture")
        .id
}

/// Overwrites the whole adjective bitmap of a stored drawer. This is the write a
/// corrupt or foreign source would leave behind.
fn write_adjective_bitmap(f: &Fixture, id: &str, bitmap: i64) {
    f.storage
        .row_store()
        .update(
            "drawers",
            BTreeMap::from([("adjectiveBitmap".to_string(), TypedValue::Bitmap(bitmap))]),
            &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(id.to_string())),
        )
        .expect("update adjectiveBitmap");
}

fn stored_adjective_bitmap(f: &Fixture, id: &str) -> i64 {
    let row = f
        .storage
        .row_store()
        .query(
            "drawers",
            Some(&StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(id.to_string()))),
            &[],
            Some(1),
            None,
        )
        .expect("query drawers")
        .remove(0)
        .values;
    match row.get("adjectiveBitmap") {
        Some(TypedValue::Bitmap(v)) | Some(TypedValue::Int(v)) => *v,
        other => panic!("adjectiveBitmap should be an integer, got {other:?}"),
    }
}

/// The refusal the S-1 accept gate gives every trust raw it does not admit. The
/// message does not name the trust: a capture, an ambient and an undeclared raw
/// share it.
const S1_ACCEPT_REFUSAL: &str =
    "accept: S-1 requires trust canonical, derived or proposed (current trust is a capture, ambient or undeclared)";

/// Every stored column of a drawer row, for the byte-identical check on a refused accept.
fn stored_row(f: &Fixture, id: &str) -> BTreeMap<String, TypedValue> {
    f.storage
        .row_store()
        .query(
            "drawers",
            Some(&StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(id.to_string()))),
            &[],
            Some(1),
            None,
        )
        .expect("query drawers")
        .remove(0)
        .values
}

/// Accept admits trust raws 3 (Canonical), 4 (Derived) and 5 (Proposed). It
/// refuses the rest of the 6-bit field: captures 0-2, Ambient 6, and the
/// undeclared raws 7-63. Every refusal is the one message, and a refused accept
/// leaves the stored row byte-identical. Each drawer is otherwise acceptable:
/// state Active (raw 0) and sensitivity Normal (raw 0). Only the trust raw varies.
#[test]
fn accept_admits_only_trust_raws_3_4_5_and_refuses_the_rest_with_one_message() {
    let f = fixture();
    let mut failures = Vec::new();
    for raw in 0..=63i64 {
        let id = capture(&f, &format!("trust raw {raw}"));
        write_adjective_bitmap(&f, &id, raw << 18);
        assert_eq!(stored_adjective_bitmap(&f, &id), raw << 18, "fixture stores trust raw {raw}");
        let before = stored_row(&f, &id);
        let outcome = f.estate.mutate_at(&id, MutationKind::Accept, None, NOW);
        if (3..=5).contains(&raw) {
            match outcome {
                Ok(()) => {
                    let state = stored_adjective_bitmap(&f, &id) & 63;
                    if state != State::Accepted.raw_value() {
                        failures.push(format!("trust raw {raw}: admitted accept left state raw {state}, expected Accepted"));
                    }
                }
                Err(err) => failures.push(format!("trust raw {raw}: accept refused with {err:?}, expected admitted")),
            }
        } else {
            match outcome {
                Err(LocusKitError::InvalidContent(msg)) if msg == S1_ACCEPT_REFUSAL => {}
                Err(LocusKitError::InvalidContent(msg)) => {
                    failures.push(format!("trust raw {raw}: refusal message is `{msg}`"));
                }
                Err(other) => failures.push(format!("trust raw {raw}: refused with {other:?}, expected InvalidContent")),
                Ok(()) => failures.push(format!("trust raw {raw}: accept admitted, expected refused")),
            }
            if stored_row(&f, &id) != before {
                failures.push(format!("trust raw {raw}: refused accept changed the stored row"));
            }
        }
    }
    assert!(failures.is_empty(), "S-1 accept gate: {} mismatches\n{}", failures.len(), failures.join("\n"));
}
