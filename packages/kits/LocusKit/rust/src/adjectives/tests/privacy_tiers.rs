// codechi:test zit
use crate::adjectives::AdjectiveSensitivity;

// --- Privacy-tier predicates: data-movement privacy tiers ---
//
// Truth table: four sensitivity values by three tier predicates. The Swift
// AdjectivePrivacyTierTests checks the same table, so both ports must agree.

// is_bulk_exportable (Normal tier)

#[test]
fn is_bulk_exportable_true_for_normal() {
    assert!(
        AdjectiveSensitivity::Normal.is_bulk_exportable(),
        "Normal is in the Normal tier — free bulk export"
    );
}

#[test]
fn is_bulk_exportable_true_for_elevated() {
    assert!(
        AdjectiveSensitivity::Elevated.is_bulk_exportable(),
        "Elevated is in the Normal tier — free bulk export"
    );
}

#[test]
fn is_bulk_exportable_false_for_restricted() {
    assert!(
        !AdjectiveSensitivity::Restricted.is_bulk_exportable(),
        "Restricted is in the Private tier — not bulk-exportable"
    );
}

#[test]
fn is_bulk_exportable_false_for_secret() {
    assert!(
        !AdjectiveSensitivity::Secret.is_bulk_exportable(),
        "Secret is in the Secret tier — not bulk-exportable"
    );
}

// requires_owner_key_for_bulk (Private tier)

#[test]
fn requires_owner_key_false_for_normal() {
    assert!(
        !AdjectiveSensitivity::Normal.requires_owner_key_for_bulk(),
        "Normal is in the Normal tier — no key required"
    );
}

#[test]
fn requires_owner_key_false_for_elevated() {
    assert!(
        !AdjectiveSensitivity::Elevated.requires_owner_key_for_bulk(),
        "Elevated is in the Normal tier — no key required"
    );
}

#[test]
fn requires_owner_key_true_for_restricted() {
    assert!(
        AdjectiveSensitivity::Restricted.requires_owner_key_for_bulk(),
        "Restricted is in the Private tier — owner key required"
    );
}

#[test]
fn requires_owner_key_false_for_secret() {
    assert!(
        !AdjectiveSensitivity::Secret.requires_owner_key_for_bulk(),
        "Secret is in the Secret tier — excluded entirely, not key-gated"
    );
}

// is_excluded_from_bulk (Secret tier)

#[test]
fn is_excluded_from_bulk_false_for_normal() {
    assert!(
        !AdjectiveSensitivity::Normal.is_excluded_from_bulk(),
        "Normal is in the Normal tier — not excluded"
    );
}

#[test]
fn is_excluded_from_bulk_false_for_elevated() {
    assert!(
        !AdjectiveSensitivity::Elevated.is_excluded_from_bulk(),
        "Elevated is in the Normal tier — not excluded"
    );
}

#[test]
fn is_excluded_from_bulk_false_for_restricted() {
    assert!(
        !AdjectiveSensitivity::Restricted.is_excluded_from_bulk(),
        "Restricted is in the Private tier — key-gated, not hard-excluded"
    );
}

#[test]
fn is_excluded_from_bulk_true_for_secret() {
    assert!(
        AdjectiveSensitivity::Secret.is_excluded_from_bulk(),
        "Secret is in the Secret tier — always excluded from bulk"
    );
}

/// Exhaustiveness: the three predicates are mutually exclusive and
/// collectively exhaustive, so exactly one is `true` for every variant. The
/// Swift AdjectivePrivacyTierTests asserts the same invariant.
#[test]
fn privacy_tier_predicates_mutually_exclusive_exhaustive() {
    let all_variants = [
        AdjectiveSensitivity::Normal,
        AdjectiveSensitivity::Elevated,
        AdjectiveSensitivity::Restricted,
        AdjectiveSensitivity::Secret,
    ];
    for variant in all_variants {
        let true_count = [
            variant.is_bulk_exportable(),
            variant.requires_owner_key_for_bulk(),
            variant.is_excluded_from_bulk(),
        ]
        .iter()
        .filter(|&&b| b)
        .count();
        assert_eq!(
            true_count, 1,
            "{variant:?}: expected exactly 1 true predicate but got {true_count}"
        );
    }
}
