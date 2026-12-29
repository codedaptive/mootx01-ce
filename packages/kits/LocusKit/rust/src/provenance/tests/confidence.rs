// codechi:test zit
use crate::provenance::Confidence;

// --- Confidence raw values (cookbook §2.5 bits 24-29, scale-gapped) ---

#[test]
fn confidence_raw_values_scale_gapped() {
    assert_eq!(Confidence::Null.raw_value(), 0);
    assert_eq!(Confidence::Low.raw_value(), 16);
    assert_eq!(Confidence::Medium.raw_value(), 32);
    assert_eq!(Confidence::High.raw_value(), 48);
    assert_eq!(Confidence::Verified.raw_value(), 56);
}

#[test]
fn confidence_roundtrip_5_cases() {
    for v in [0i64, 16, 32, 48, 56] {
        assert_eq!(Confidence::from_raw(v).raw_value(), v);
    }
}

#[test]
fn confidence_scale_gap_values_fall_back() {
    // The scale gaps between named raws fall back to Null per cookbook §2.5.
    assert_eq!(Confidence::from_raw(1), Confidence::Null);
    assert_eq!(Confidence::from_raw(15), Confidence::Null);
    assert_eq!(Confidence::from_raw(17), Confidence::Null);
    assert_eq!(Confidence::from_raw(63), Confidence::Null);
}

#[test]
fn confidence_ord_preserves_scale() {
    assert!(Confidence::Null < Confidence::Low);
    assert!(Confidence::Low < Confidence::Medium);
    assert!(Confidence::Medium < Confidence::High);
    assert!(Confidence::High < Confidence::Verified);
    assert!(Confidence::Verified > Confidence::Null);
}

#[test]
fn confidence_filter_example() {
    let values = [
        Confidence::Null,
        Confidence::Low,
        Confidence::Medium,
        Confidence::High,
        Confidence::Verified,
    ];
    let filtered: Vec<_> = values
        .iter()
        .filter(|&&c| c >= Confidence::Medium)
        .collect();
    assert_eq!(filtered.len(), 3); // Medium, High, Verified
}
