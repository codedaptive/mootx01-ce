// codechi:test rit
//! State and operational bitmap mutation on `SqliteDrawerStore`.

use locus_kit::adjectives::{State, Trust};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::error::LocusKitError;
use substrate_lib::row_state::RowVerb;

use super::support::{NOW, TempDb, open_sqlite, sample_drawer};

// ---------------------------------------------------------------------------
// § 4 — Bitmap mutation paths (parity)
// ---------------------------------------------------------------------------

#[test]
fn mutate_state_validates_and_preserves_upper_axes() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());
    let mut d = sample_drawer("11111111-1111-4111-8111-111111111111", "w", "k", "hi");
    // Trust at bits 18-23; Canonical (raw 3) satisfies S-1.
    d.adjective_bitmap = Trust::Canonical.raw_value() << 18;
    store.add_drawer(&d, NOW).unwrap();
    store
        .mutate_state(
            "11111111-1111-4111-8111-111111111111",
            State::Contested,
            RowVerb::Contest,
            "alice",
            None,
            NOW + 1,
        )
        .unwrap();
    let back = store
        .get_drawer("11111111-1111-4111-8111-111111111111")
        .unwrap()
        .unwrap();
    // Lower 6 bits = state field; upper axes preserved.
    assert_eq!(back.adjective_bitmap & 0x3F, State::Contested.raw_value());
    assert_eq!(
        (back.adjective_bitmap >> 18) & 0x3F,
        Trust::Canonical.raw_value()
    );
}

#[test]
fn mutate_state_rejects_illegal_transition() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());
    let d = sample_drawer("11111111-1111-4111-8111-111111111111", "w", "k", "hi");
    store.add_drawer(&d, NOW).unwrap();
    let err = store
        .mutate_state(
            "11111111-1111-4111-8111-111111111111",
            State::Accepted,
            RowVerb::Observe,
            "alice",
            None,
            NOW + 1,
        )
        .unwrap_err();
    match err {
        LocusKitError::InvalidContent(msg) => {
            // The gate's message uses English names, not the Debug variant name
            // "IllegalTransition".
            assert!(
                msg.contains("illegal state transition"),
                "expected gate-rejection text, got: {}",
                msg
            );
        }
        other => panic!("expected InvalidContent, got {:?}", other),
    }
}

#[test]
fn mutate_operational_persists() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());
    let d = sample_drawer("11111111-1111-4111-8111-111111111111", "w", "k", "hi");
    store.add_drawer(&d, NOW).unwrap();
    store
        .mutate_operational(
            "11111111-1111-4111-8111-111111111111",
            0x100,
            "alice",
            None,
            NOW + 1,
        )
        .unwrap();
    let back = store
        .get_drawer("11111111-1111-4111-8111-111111111111")
        .unwrap()
        .unwrap();
    // sample_drawer has operational_bitmap = 0, and drawer_values does not OR in
    // bit 27 at persist time. After mutate_operational(0x100), the gate writes
    // the declared slots from 0x100 onto the prior (0), yielding 0x100 exactly.
    // Bits 27-30 are declared vocabulary slots; the mutation carries their
    // prior value (0) through, so no masking is needed.
    assert_eq!(back.operational_bitmap, 0x100);
}
