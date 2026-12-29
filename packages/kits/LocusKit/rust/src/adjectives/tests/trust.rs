// codechi:test zit
use crate::adjectives::Trust;

// --- Trust raw values + Ord (bits 18–23) ---

#[test]
fn trust_raw_values() {
    assert_eq!(Trust::Verbatim.raw_value(), 0);
    assert_eq!(Trust::Observed.raw_value(), 1);
    assert_eq!(Trust::Imported.raw_value(), 2);
    assert_eq!(Trust::Canonical.raw_value(), 3);
    assert_eq!(Trust::Derived.raw_value(), 4);
    assert_eq!(Trust::Proposed.raw_value(), 5);
    assert_eq!(Trust::Ambient.raw_value(), 6);
}

#[test]
fn trust_roundtrip_all_seven_cases() {
    for v in 0i64..=6 {
        assert_eq!(
            Trust::from_raw(v).raw_value(),
            v,
            "round-trip failed for raw {v}"
        );
    }
}

#[test]
fn trust_reserved_fails_closed_to_ambient() {
    // Raw values 7–63 are reserved per cookbook §2.3; negatives are not
    // declared either. All of them decode to Ambient (raw 6).
    assert_eq!(Trust::from_raw(7), Trust::Ambient);
    assert_eq!(Trust::from_raw(63), Trust::Ambient);
    assert_eq!(Trust::from_raw(-1), Trust::Ambient);
}

/// Trust is ordered strictly by raw value: a lower raw value sorts lower.
#[test]
fn trust_ordering() {
    assert!(Trust::Verbatim < Trust::Observed);
    assert!(Trust::Observed < Trust::Imported);
    assert!(Trust::Imported < Trust::Canonical);
    assert!(Trust::Canonical < Trust::Derived);
    assert!(Trust::Derived < Trust::Proposed);
    assert!(Trust::Proposed < Trust::Ambient);
    // Transitivity spot-check
    assert!(Trust::Verbatim < Trust::Ambient);
    assert!(Trust::Proposed >= Trust::Canonical);
}

#[test]
fn trust_filter_example() {
    // Retrieval-layer pattern: "only drawers with trust >= Canonical"
    let values = [
        Trust::Verbatim,
        Trust::Observed,
        Trust::Canonical,
        Trust::Proposed,
        Trust::Ambient,
    ];
    let filtered: Vec<_> = values.iter().filter(|&&t| t >= Trust::Canonical).collect();
    assert_eq!(filtered.len(), 3); // Canonical, Proposed, Ambient
}
