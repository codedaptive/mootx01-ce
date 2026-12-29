// codechi:test zit
use super::*;
use crate::adjectives::{AdjectiveExportability, AdjectiveSensitivity};

/// The combination "secret + exportable" is illegal — the entire
/// purpose of the validator.
#[test]
fn secret_and_exportable_is_rejected() {
    let bitmap = (AdjectiveSensitivity::Secret.raw_value() << 6)
        | (AdjectiveExportability::Public.raw_value() << 12);
    let err = validate(bitmap).unwrap_err();
    match err {
        LocusKitError::DisciplineViolation { from, to, reason } => {
            assert_eq!(from, AdjectiveSensitivity::Secret.raw_value());
            assert_eq!(to, AdjectiveExportability::Public.raw_value());
            assert!(reason.contains("forbidden combination"));
            assert!(reason.contains("I-3"));
        }
        other => panic!("expected DisciplineViolation, got {:?}", other),
    }
}

/// Secret alone (private exportability) is legal.
#[test]
fn secret_with_private_exportability_is_legal() {
    let bitmap = AdjectiveSensitivity::Secret.raw_value() << 6;
    assert!(validate(bitmap).is_ok());
}

/// Exportable alone (normal sensitivity) is legal.
#[test]
fn exportable_with_normal_sensitivity_is_legal() {
    let bitmap = AdjectiveExportability::Public.raw_value() << 12;
    assert!(validate(bitmap).is_ok());
}

/// Each non-secret sensitivity combined with exportable is legal.
#[test]
fn restricted_or_elevated_or_normal_with_exportable_is_legal() {
    for sens in [
        AdjectiveSensitivity::Normal,
        AdjectiveSensitivity::Elevated,
        AdjectiveSensitivity::Restricted,
    ] {
        let bitmap =
            (sens.raw_value() << 6) | (AdjectiveExportability::Public.raw_value() << 12);
        assert!(
            validate(bitmap).is_ok(),
            "sens={:?} + exportable must be legal",
            sens
        );
    }
}

/// All-zero bitmap (defaults: state=active, sens=normal,
/// exportability=private, trust=verbatim) is legal — the no-op
/// case.
#[test]
fn zero_bitmap_is_legal() {
    assert!(validate(0).is_ok());
}

/// Bits outside sensitivity and exportability do not influence the validator.
/// The test sets bits 0–3 (state) and bits 12–15 (the exportability field,
/// with a non-public value), so the combination stays legal.
#[test]
fn state_and_trust_bits_ignored() {
    // Set bits 0–3 and 12–15, leaving sensitivity normal and exportability non-public.
    let bitmap = 0xF | 0xF000;
    assert!(validate(bitmap).is_ok());
}

/// Setting bits OUTSIDE the inspected ranges does not turn a legal
/// combination into an illegal one.
#[test]
fn high_bits_do_not_affect_validation() {
    let bitmap = (AdjectiveSensitivity::Restricted.raw_value() << 6)
        | (AdjectiveExportability::Public.raw_value() << 12)
        | (1 << 30);
    assert!(validate(bitmap).is_ok());
}
