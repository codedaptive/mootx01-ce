// codechi:test rit
use super::{declared, reason};

#[test]
fn the_reason_names_the_cause_and_the_table_and_no_value() {
    assert_eq!(reason(8 << 6, "drawers"), "undeclared access value mapped to the next declared value (drawers)");
    assert_eq!(reason(48 << 6 | 32 << 12, "kg_facts"), "secret with public exportability written private, I-22 (kg_facts)");
}

#[test]
fn declared_maps_each_undeclared_value_up_and_leaves_declared_ones() {
    for (raw, tier) in [(1, 16), (8, 16), (15, 16), (17, 32), (31, 32), (33, 48), (47, 48), (50, 48), (63, 48)] {
        assert_eq!((declared(raw << 6) >> 6) & 63, tier, "sensitivity raw {raw}");
    }
    for tier in [0i64, 16, 32, 48] {
        assert_eq!(declared(tier << 6 | 5 << 18 | 3), tier << 6 | 5 << 18 | 3);
    }
    assert_eq!((declared(9 << 18) >> 18) & 63, 6, "trust above ambient becomes ambient");
    assert_eq!((declared(63 << 18) >> 18) & 63, 6);
    // 40 with public exportability maps to secret, which I-22 makes private,
    // on every table (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Upgrade).
    let mapped = declared(40 << 6 | 32 << 12);
    assert_eq!(((mapped >> 6) & 63, (mapped >> 12) & 63), (48, 0));
    // Declared but secret and public: written private.
    assert_eq!(declared(48 << 6 | 32 << 12), 48 << 6);
    assert_eq!(declared(32 << 6 | 32 << 12), 32 << 6 | 32 << 12, "restricted and public is left");
}

#[test]
fn fileable_refuses_an_accepted_row_above_elevated_and_admits_it_at_elevated() {
    use super::fileable;
    use substrate_types::RowState;
    let accepted = RowState::Accepted as i64;
    // Trust 3 (canonical) satisfies S-1, so only S-4 decides.
    assert!(!fileable(accepted | 32 << 6 | 3 << 18, 0, 0), "accepted and restricted: S-4");
    assert!(fileable(accepted | 16 << 6 | 3 << 18, 0, 0), "accepted and elevated");
    assert!(fileable(32 << 6, 0, 0), "active and restricted");
}

#[test]
fn fileable_refuses_every_undeclared_state_raw() {
    use super::fileable;
    // Undeclared state raws are the gaps of RowState: 4-15, 20-31 and 34-63.
    // The state field is adjective bits 0-5, so the raw is the whole
    // adjective here, with no access, operational or provenance bits set. A
    // raw that is no declared RowState is not fileable.
    for raw in (4i64..=15).chain(20..=31).chain(34..=63) {
        assert!(!fileable(raw, 0, 0), "undeclared state raw {raw} must not be fileable");
    }
    for raw in [4i64, 15, 63] {
        assert!(!fileable(raw, 0, 0), "undeclared state raw {raw} must not be fileable");
    }
}

#[test]
fn fileable_on_declared_state_raws_with_empty_access_keeps_its_current_value() {
    use super::fileable;
    // Declared state raws (RowState::from_raw): Active 0, Pending 1,
    // Contested 2, Accepted 3, Superseded 16, Decayed 17, Withdrawn 18,
    // Expired 19, Rejected 32, Tombstoned 33. With every access, operational
    // and provenance bit clear, the forbidden-combination checks (I-22, S-1,
    // S-2, S-4) decide each one. Accepted is refused by S-1, which reads the
    // trust raw 0 (Verbatim) as below Canonical (3). Withdrawn and Rejected
    // pass S-2 because their own raws are set. Every other raw has no check
    // to fail. This pins the current result for each declared raw.
    let expected: [(i64, bool); 10] = [
        (0, true),
        (1, true),
        (2, true),
        (3, false),
        (16, true),
        (17, true),
        (18, true),
        (19, true),
        (32, true),
        (33, true),
    ];
    for (raw, admitted) in expected {
        assert_eq!(fileable(raw, 0, 0), admitted, "declared state raw {raw}");
    }
}
