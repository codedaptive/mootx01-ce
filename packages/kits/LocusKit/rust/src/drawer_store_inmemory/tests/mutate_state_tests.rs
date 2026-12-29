// codechi:test rit
//! State mutations: transition validation and S-1 promote enforcement.
//! It stays over 150 lines: one behaviour's tests, under 300 (small-files rule 4).
use super::*;

#[test]
fn mutate_state_validates_and_preserves_upper_axes() {
    let store = open_store();
    let mut d = sample_drawer("11111111-1111-4111-8111-111111111111", "w", "k", "hi");
    d.adjective_bitmap = Trust::Canonical.raw_value() << 18; // state=Active=0, trust=Canonical (cookbook §2.3)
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
    // Upper axes preserved, state flipped.
    assert_eq!(back.adjective_bitmap & 0x3F, State::Contested.raw_value());
    assert_eq!(
        (back.adjective_bitmap >> 18) & 0x3F,
        Trust::Canonical.raw_value()
    );
}

#[test]
fn mutate_state_rejects_illegal_transition() {
    let store = open_store();
    let d = sample_drawer("11111111-1111-4111-8111-111111111111", "w", "k", "hi");
    store.add_drawer(&d, NOW).unwrap();
    // Active → Accepted via MutateConfirm is not in the legal table.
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
            // The message uses English names, not the Debug variant name
            // "IllegalTransition". Assert on the semantic substring of the English text.
            assert!(
                msg.contains("illegal state transition"),
                "expected gate-rejection message containing 'illegal state transition', got: {}",
                msg
            );
        }
        other => panic!("expected InvalidContent (gate rejection), got {:?}", other),
    }
}

// -----------------------------------------------------------------
// S-1 enforcement (cookbook §9.5 and §2.6)
// -----------------------------------------------------------------

#[test]
fn mutate_state_s1_rejects_low_trust_promote() {
    let store = open_store();
    let mut d = sample_drawer("11111111-1111-4111-8111-111111111111", "w", "k", "hi");
    // Cookbook §2.3: state at bits 0-5 (active = raw 0), trust at
    // bits 18-23. Trust=Observed (raw 1) is BELOW Canonical (raw 3),
    // so promoting to Accepted must violate S-1.
    d.adjective_bitmap = Trust::Observed.raw_value() << 18;
    store.add_drawer(&d, NOW).unwrap();

    let err = store
        .mutate_state(
            "11111111-1111-4111-8111-111111111111",
            State::Accepted,
            RowVerb::Promote,
            "alice",
            None,
            NOW + 1,
        )
        .unwrap_err();
    match err {
        LocusKitError::InvalidContent(msg) => {
            assert!(
                msg.contains("S-1"),
                "expected S-1 invariant violation via gate, got: {}",
                msg
            );
        }
        other => panic!("expected InvalidContent (gate rejection), got {:?}", other),
    }

    // Row state unchanged after rejected mutation.
    let back = store
        .get_drawer("11111111-1111-4111-8111-111111111111")
        .unwrap()
        .unwrap();
    assert_eq!(back.adjective_bitmap & 0x3F, State::Active.raw_value());
    assert_eq!(
        (back.adjective_bitmap >> 18) & 0x3F,
        Trust::Observed.raw_value()
    );
}

// S-1 at the store gate itself: SubstrateLib admits an accepted row only at
// trust raw 3, 4 or 5. Raw 6 (ambient) and raw 7 (undeclared; no Trust
// variant) are refused by mutate_state, not only by the estate accept
// pre-check.
#[test]
fn mutate_state_s1_refuses_ambient_and_undeclared_promote() {
    for trust_raw in [6_i64, 7] {
        let store = open_store();
        let id = "11111111-1111-4111-8111-111111111111";
        // The add gate refuses trust raws 6 and 7 as field values, so file
        // at trust 0 and write the raw straight to storage below the gate.
        let d = sample_drawer(id, "w", "k", "hi");
        store.add_drawer(&d, NOW).unwrap();
        let mut vals = BTreeMap::new();
        vals.insert("adjectiveBitmap".to_string(), TypedValue::Bitmap(trust_raw << 18));
        store.storage().row_store().update(
            T_DRAWERS, vals,
            &StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(id.to_string())),
        ).unwrap();

        let err = store
            .mutate_state(id, State::Accepted, RowVerb::Promote, "alice", None, NOW + 1)
            .unwrap_err();
        match err {
            LocusKitError::InvalidContent(msg) => {
                assert!(
                    msg.contains("S-1"),
                    "trust raw {trust_raw}: expected S-1 refusal via gate, got: {msg}"
                );
            }
            other => panic!("trust raw {trust_raw}: expected InvalidContent, got {other:?}"),
        }

        // Row state unchanged after rejected mutation.
        let back = store.get_drawer(id).unwrap().unwrap();
        assert_eq!(back.adjective_bitmap & 0x3F, State::Active.raw_value());
        assert_eq!((back.adjective_bitmap >> 18) & 0x3F, trust_raw);
    }
}

#[test]
fn mutate_state_s1_accepts_canonical_trust_promote() {
    let store = open_store();
    let mut d = sample_drawer("22222222-2222-4222-8222-222222222222", "w", "k", "hi");
    // Trust=Canonical (raw 3) satisfies S-1.
    d.adjective_bitmap = Trust::Canonical.raw_value() << 18;
    store.add_drawer(&d, NOW).unwrap();

    store
        .mutate_state(
            "22222222-2222-4222-8222-222222222222",
            State::Accepted,
            RowVerb::Promote,
            "alice",
            None,
            NOW + 1,
        )
        .unwrap();

    let back = store
        .get_drawer("22222222-2222-4222-8222-222222222222")
        .unwrap()
        .unwrap();
    assert_eq!(back.adjective_bitmap & 0x3F, State::Accepted.raw_value());
    assert_eq!(
        (back.adjective_bitmap >> 18) & 0x3F,
        Trust::Canonical.raw_value()
    );
}
