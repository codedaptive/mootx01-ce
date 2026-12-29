// codechi:test rit
// AssociationRules rule mining over an estate: an empty estate, co-occurring
// labels producing rules, and determinism.
use crate::association_rules_recipe::run_association_rules;
use crate::association_rules_recipe::support::{
    NOW,
    capture_drawer,
    coord_with_estate,
    unconfirmed,
    zero_thresholds,
};
use locus_kit::drawer_operational::{CaptureChannel, ContentKind};

// CK-AR-1: empty estate — no drawers recalled, no rules.
#[test]
fn empty_estate_yields_no_rules() {
    let (coord, h) = coord_with_estate();
    let out = run_association_rules(&coord, &h, unconfirmed(), zero_thresholds(), NOW).unwrap();
    assert!(out.rules.is_empty());
    assert_eq!(out.drawer_count, 0);
}

// CK-AR-2: co-occurring labels produce rules.
//
// 4 drawers with room "study" + kind:prose + channel:typed.
// 4 drawers with room "work" + kind:code + channel:voiced.
// Labels co-occurring within each drawer produce high-confidence rules.
#[test]
fn co_occurring_labels_produce_rules() {
    let (coord, h) = coord_with_estate();
    for _ in 0..4 {
        capture_drawer(
            &coord,
            &h,
            "study",
            ContentKind::Prose,
            CaptureChannel::Typed,
        );
        capture_drawer(
            &coord,
            &h,
            "work",
            ContentKind::Code,
            CaptureChannel::Voiced,
        );
    }
    let out = run_association_rules(&coord, &h, unconfirmed(), zero_thresholds(), NOW).unwrap();
    assert!(!out.rules.is_empty());
    assert_eq!(out.drawer_count, 8);
    // Every rule has non-empty string labels.
    for rule in &out.rules {
        assert!(!rule.antecedent.is_empty());
        assert!(!rule.consequent.is_empty());
        assert!(rule.support > 0.0);
    }
}

// CK-AR-5: determinism — same estate, same output twice.
#[test]
fn rules_are_deterministic() {
    let (coord, h) = coord_with_estate();
    for _ in 0..3 {
        capture_drawer(
            &coord,
            &h,
            "study",
            ContentKind::Prose,
            CaptureChannel::Typed,
        );
        capture_drawer(
            &coord,
            &h,
            "work",
            ContentKind::Code,
            CaptureChannel::Voiced,
        );
    }
    let first =
        run_association_rules(&coord, &h, unconfirmed(), zero_thresholds(), NOW).unwrap();
    let second =
        run_association_rules(&coord, &h, unconfirmed(), zero_thresholds(), NOW).unwrap();
    assert_eq!(first.rules.len(), second.rules.len());
    for (a, b) in first.rules.iter().zip(second.rules.iter()) {
        assert_eq!(a.antecedent, b.antecedent);
        assert_eq!(a.consequent, b.consequent);
    }
}
