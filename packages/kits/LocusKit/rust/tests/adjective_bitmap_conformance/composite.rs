// codechi:test zit
//! All four axes set at once round-trip.
//!
//! Full composite (all four axes simultaneously)

use locus_kit::adjectives::{AdjectiveExportability, AdjectiveSensitivity, State, Trust};

/// state=Contested(2) | sensitivity=Elevated(16)<<6 | exportability=Private(0)<<12 | trust=Observed(1)<<18
/// = 2 | 1024 | 0 | 262144 = 263170 = 0x40402.
#[test]
fn composite_four_axis_roundtrip() {
    let raw: i64 = State::Contested.raw_value()
        | (AdjectiveSensitivity::Elevated.raw_value() << 6)
        | (AdjectiveExportability::Private.raw_value() << 12)
        | (Trust::Observed.raw_value() << 18);
    assert_eq!(
        raw, 0x40402,
        "composite encoding mismatch: {} != 0x40402",
        raw
    );

    assert_eq!(State::from_raw(raw & 0x3F), State::Contested);
    assert_eq!(
        AdjectiveSensitivity::from_raw((raw >> 6) & 0x3F),
        AdjectiveSensitivity::Elevated
    );
    assert_eq!(
        AdjectiveExportability::from_raw((raw >> 12) & 0x3F),
        AdjectiveExportability::Private
    );
    assert_eq!(Trust::from_raw((raw >> 18) & 0x3F), Trust::Observed);
}
