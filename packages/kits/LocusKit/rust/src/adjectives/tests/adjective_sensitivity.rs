// codechi:test zit
use crate::adjectives::AdjectiveSensitivity;

// --- AdjectiveSensitivity raw values (bits 6–11, cookbook §2.3 scale-gapped) ---

#[test]
fn adjective_sensitivity_raw_values_match_cookbook() {
    assert_eq!(AdjectiveSensitivity::Normal.raw_value(), 0);
    assert_eq!(AdjectiveSensitivity::Elevated.raw_value(), 16);
    assert_eq!(AdjectiveSensitivity::Restricted.raw_value(), 32);
    assert_eq!(AdjectiveSensitivity::Secret.raw_value(), 48);
}

#[test]
fn adjective_sensitivity_roundtrip() {
    for &v in &[0i64, 16, 32, 48] {
        assert_eq!(AdjectiveSensitivity::from_raw(v).raw_value(), v);
    }
}

#[test]
fn adjective_sensitivity_gap_values_fail_closed_to_secret() {
    for v in [1i64, 4, 8, 12, 15, 17, 31, 33, 47, 49, 63, -1, 255] {
        assert_eq!(
            AdjectiveSensitivity::from_raw(v),
            AdjectiveSensitivity::Secret,
            "expected Secret fail-closed decode for raw {v}"
        );
    }
}
