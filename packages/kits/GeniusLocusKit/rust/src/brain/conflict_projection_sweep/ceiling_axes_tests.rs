// codechi:test rit
// Ceiling-axis tests: sourceless facts get their own slot, and the drawer and
// fact axes are symmetric and independent.

use super::test_support::{fact, normal_drawers, seconds, sensitive_fact};
use super::*;
use std::collections::HashSet;

use locus_kit::adjectives::AdjectiveSensitivity;
use substrate_ml::conflict_projection::ConflictRuleRegistry;

/// Sourceless facts get their own ceiling slot and cannot contaminate
/// anything else.
///
/// Facts filed with no source drawer id all share the drawer key `""`.
/// That shared key is why fact tiers are not folded into a drawer-keyed
/// map: doing so would store
/// one Secret sourceless fact's tier under `""` and hand it to every
/// other sourceless fact in the estate. Keying on the evidence
/// locator gives each fact a slot of its own regardless of source.
///
/// Two facts about the terrain are asserted together here so a later
/// reader does not mistake the second for a bug and "fix" it:
///
/// 1. A pair with an empty `source_drawer_id` on either side is
///    InvalidInput at the evaluator (SubstrateML
///    `conflict_projection.rs`). It never becomes a finding,
///    so it never reaches a ceiling — which means the `""` collision
///    cannot surface through a finding as the code stands. The
///    per-fact keying is what guarantees it still could not if that
///    guard were ever relaxed.
/// 2. A sourceless Secret fact sharing a sweep with an unrelated
///    sourced pair leaves that pair's ceiling at Normal.
///
/// The discriminating test for the drawer-keyed fold is
/// `unrelated_normal_facts_sharing_a_drawer_are_not_over_redacted`;
/// this one pins the sourceless corner of the same contract.
#[test]
fn sourceless_facts_get_their_own_ceiling_slot() {
    let report = run_sweep(
        &[
            // An ordinary sourced pair, both Normal.
            fact("f1", "Sarah Chen C0", "Acme Robotics", "d1"),
            fact("f2", "Sarah Chen C0", "Beta Corp", "d2"),
            // A SECRET sourceless fact, and a sourced claim on the
            // same coordinate so the two actually pair.
            sensitive_fact(
                "f3",
                "Noor Haddad C1",
                "Vireo Systems",
                "",
                AdjectiveSensitivity::Secret,
            ),
            fact("f4", "Noor Haddad C1", "Beta Corp", "d2"),
        ],
        &seconds(&[("", 500), ("d1", 500), ("d2", 500)]),
        &normal_drawers(),
        &HashSet::new(),
        &ConflictRuleRegistry::v01(),
        SWEEP_DEFAULT_BUCKET_CAP,
    );

    assert_eq!(report.pairs_evaluated, 2);
    // (1) The sourceless pair is judged InvalidInput, never a finding.
    assert_eq!(report.counts.unknown_or_invalid, 1);
    // (2) The unrelated sourced pair keeps its Normal ceiling.
    assert_eq!(report.counts.proven_contradiction, 1);
    assert_eq!(
        report.proven[0].sensitivity_ceiling_raw,
        AdjectiveSensitivity::Normal.raw_value()
    );
}

/// The two axes are symmetric and independent. A Restricted DRAWER
/// under a Normal fact still yields a Restricted ceiling, and a
/// Restricted FACT under a Normal drawer yields the same ceiling.
/// Neither axis can be satisfied by the other.
#[test]
fn drawer_axis_and_fact_axis_are_symmetric() {
    let restricted_raw = AdjectiveSensitivity::Restricted.raw_value();
    let times = seconds(&[("d1", 500), ("d2", 500)]);
    let reg = ConflictRuleRegistry::v01();

    // Restricted DRAWER, Normal facts.
    let by_drawer = run_sweep(
        &[
            fact("f1", "Sarah Chen C0", "Acme Robotics", "d1"),
            fact("f2", "Sarah Chen C0", "Beta Corp", "d2"),
        ],
        &times,
        &seconds(&[
            ("d1", AdjectiveSensitivity::Normal.raw_value()),
            ("d2", restricted_raw),
        ]),
        &HashSet::new(),
        &reg,
        SWEEP_DEFAULT_BUCKET_CAP,
    );
    assert_eq!(by_drawer.proven[0].sensitivity_ceiling_raw, restricted_raw);

    // Restricted FACT, Normal drawers.
    let by_fact = run_sweep(
        &[
            fact("f1", "Sarah Chen C0", "Acme Robotics", "d1"),
            sensitive_fact(
                "f2",
                "Sarah Chen C0",
                "Beta Corp",
                "d2",
                AdjectiveSensitivity::Restricted,
            ),
        ],
        &times,
        &normal_drawers(),
        &HashSet::new(),
        &reg,
        SWEEP_DEFAULT_BUCKET_CAP,
    );
    assert_eq!(by_fact.proven[0].sensitivity_ceiling_raw, restricted_raw);
}
