// codechi:test zit
// Decline-matrix tests: every direction of the tier ordering, the exact
// renewal boundary, unknown tiers and label-family classification.

use super::*;

#[test]
fn decline_matrix_every_direction_of_the_tier_ordering() {
    let t1_reject = vec![(Some(1u8), "dcp: rule@1 result=x".to_string())];
    let t3_reject = vec![(Some(3u8), "tier3:value_divergence@1 score=0.8".to_string())];

    // HIGHER-tier rejection suppresses lower tiers of the pair —
    // a user who rejected the proof does not want the maybe.
    assert!(decline_matrix_suppresses(2, "tier2:word_exclusion@1", &t1_reject));
    assert!(decline_matrix_suppresses(3, "tier3:value_divergence@1", &t1_reject));
    // Same tier + same renewal key: durable (F14).
    assert!(decline_matrix_suppresses(1, "dcp: rule@1", &t1_reject));
    // Same tier, version bump: renews (F15 / cue-version bump).
    assert!(!decline_matrix_suppresses(1, "dcp: rule@2", &t1_reject));
    assert!(!decline_matrix_suppresses(3, "tier3:value_divergence@2", &t3_reject));
    // LOWER-tier rejection never suppresses a higher tier: a
    // rejected lexical guess is not a rejection of a typed proof.
    assert!(!decline_matrix_suppresses(1, "dcp: rule@1", &t3_reject));
    assert!(!decline_matrix_suppresses(2, "tier2:word_exclusion@1", &t3_reject));
}

/// A same-tier renewal key matches a withdrawn label only as a whole
/// token: `@1` must not claim the `@10` label.
#[test]
fn decline_matrix_renewal_boundary_is_exact() {
    let withdrawn = |label: &str| vec![(Some(3u8), label.to_string())];
    assert!(
        !decline_matrix_suppresses(3, "tier3:cue@1", &withdrawn("tier3:cue@10 score=0.9")),
        "key tier3:cue@1 must not match label tier3:cue@10 score=0.9"
    );
    assert!(
        decline_matrix_suppresses(3, "tier3:cue@1", &withdrawn("tier3:cue@1 score=0.9")),
        "key tier3:cue@1 must match label tier3:cue@1 score=0.9"
    );
    assert!(
        decline_matrix_suppresses(3, "tier3:cue@1", &withdrawn("tier3:cue@1")),
        "key tier3:cue@1 must match the bare label tier3:cue@1"
    );
    assert!(
        decline_matrix_suppresses(
            3,
            "tier3:cue@1",
            &withdrawn("tier3:cue@1 [locus-proposal:v1;replay=ab]")
        ),
        "key tier3:cue@1 must match a label carrying a replay suffix"
    );
    assert!(
        !decline_matrix_suppresses(
            1,
            "dcp: rule@1",
            &[(Some(1u8), "dcp: rule@10 result=x".to_string())]
        ),
        "key dcp: rule@1 must not match label dcp: rule@10 result=x"
    );
}

/// A withdrawn record whose tier is unknown (foreign label) never
/// suppresses, even when its label would match the renewal key.
#[test]
fn decline_matrix_ignores_unknown_tier() {
    assert!(
        !decline_matrix_suppresses(1, "dcp: rule@1", &[(None, "dcp: rule@1 result=x".to_string())]),
        "a None-tier withdrawn record must not suppress"
    );
}

#[test]
fn rejection_tier_classifies_the_matrix_label_families_only() {
    assert_eq!(rejection_tier_of_label("dcp: rule@1 result=x"), Some(1));
    assert_eq!(rejection_tier_of_label("tier2:word_exclusion@1 score=1"), Some(2));
    assert_eq!(rejection_tier_of_label("tier3:value_divergence@1 score=1"), Some(3));
    // hunter:/foreign labels stay outside the matrix.
    assert_eq!(rejection_tier_of_label("hunter: value_divergence score=0.9"), None);
    assert_eq!(rejection_tier_of_label("supersedes"), None);
}
