// codechi:test rit
// Per-fact sensitivity ceiling tests: a fact's own tier raises the ceiling,
// is carried rather than dropped, and never redacts its drawer-mates.
// Over 150 lines: the tests of the per-fact sensitivity ceiling; the conversion splits a test file only past 300 lines.

use super::test_support::{fact, normal_drawers, seconds, sensitive_fact};
use super::*;
use std::collections::HashSet;

use locus_kit::adjectives::AdjectiveSensitivity;
use substrate_ml::conflict_projection::ConflictRuleRegistry;

/// A RESTRICTED fact anchored to a NORMAL drawer must raise the ceiling: the
/// renderer would otherwise emit the whole PROVEN block (result id, rule,
/// coordinate, value digests, temporal bases, reasons, dense source rows) for
/// a claim the legacy contradiction view filters out on the fact's own tier.
///
/// The renderer's thresholds are asserted here as inequalities rather
/// than by calling it: AriaMcpKit sits above this kit and cannot be
/// reached from these tests. The two predicates mirror
/// AriaMcpKit's Swift renderer in `RecipeTools.swift` (`>= secretRaw` → drop the
/// finding; `>= restrictedRaw` → coordinate digest only).
#[test]
fn restricted_fact_on_normal_drawer_raises_ceiling() {
    let restricted = sensitive_fact(
        "f1",
        "Sarah Chen C0",
        "Acme Robotics",
        "d1",
        AdjectiveSensitivity::Restricted,
    );

    let report = run_sweep(
        &[restricted, fact("f2", "Sarah Chen C0", "Beta Corp", "d2")],
        &seconds(&[("d1", 500), ("d2", 500)]),
        &normal_drawers(),
        &HashSet::new(),
        &ConflictRuleRegistry::v01(),
        SWEEP_DEFAULT_BUCKET_CAP,
    );

    assert_eq!(report.counts.proven_contradiction, 1);
    let finding = &report.proven[0];
    // Restricted exactly — which puts it AT the renderer's digest
    // threshold (`>= restrictedRaw` in `RecipeTools.swift`) and BELOW
    // its suppression threshold (`>= secretRaw` there): a coordinate
    // digest is emitted in place of the PROVEN block, and the finding
    // is not dropped. The restricted tier exists so a sensitive
    // conflict can still be signalled without disclosure.
    assert_eq!(
        finding.sensitivity_ceiling_raw,
        AdjectiveSensitivity::Restricted.raw_value()
    );
    assert!(finding.sensitivity_ceiling_raw < AdjectiveSensitivity::Secret.raw_value());
}

/// A SECRET fact on a Normal drawer takes the finding past the
/// renderer's suppression threshold entirely (`>= secretRaw` in `RecipeTools.swift`):
/// no line is emitted at all, not even the coordinate digest.
#[test]
fn secret_fact_on_normal_drawer_suppresses_the_finding() {
    let secret = sensitive_fact(
        "f1",
        "Sarah Chen C0",
        "Acme Robotics",
        "d1",
        AdjectiveSensitivity::Secret,
    );

    let report = run_sweep(
        &[secret, fact("f2", "Sarah Chen C0", "Beta Corp", "d2")],
        &seconds(&[("d1", 500), ("d2", 500)]),
        &normal_drawers(),
        &HashSet::new(),
        &ConflictRuleRegistry::v01(),
        SWEEP_DEFAULT_BUCKET_CAP,
    );

    assert_eq!(report.counts.proven_contradiction, 1);
    assert!(
        report.proven[0].sensitivity_ceiling_raw
            >= AdjectiveSensitivity::Secret.raw_value()
    );
}

/// The finding is carried, never dropped. A sensitive fact still
/// projects, still pairs, and still proves — only its disclosure is
/// reduced. Filtering sensitive facts out ahead of projection (the
/// legacy view's approach) would remove them from contradiction
/// detection altogether and leave the renderer's restricted tier with
/// nothing to render.
#[test]
fn sensitive_fact_still_proves_and_is_counted() {
    let report = run_sweep(
        &[
            sensitive_fact(
                "f1",
                "Sarah Chen C0",
                "Acme Robotics",
                "d1",
                AdjectiveSensitivity::Secret,
            ),
            fact("f2", "Sarah Chen C0", "Beta Corp", "d2"),
        ],
        &seconds(&[("d1", 500), ("d2", 500)]),
        &normal_drawers(),
        &HashSet::new(),
        &ConflictRuleRegistry::v01(),
        SWEEP_DEFAULT_BUCKET_CAP,
    );
    assert_eq!(report.diagnostics.projected, 2);
    assert_eq!(report.pairs_evaluated, 1);
    assert_eq!(report.proven.len(), 1);
    assert!(report.proven[0]
        .outcome
        .reasons
        .contains(&substrate_ml::conflict_projection::ConflictReason::ValuesExclusive));
}

/// No over-redaction. `f1` and `f2` are Normal facts that prove
/// against each other; `f3` is a Restricted fact on an unrelated
/// coordinate that happens to share `f1`'s source drawer. The finding
/// must still render in full.
///
/// Guards against folding each
/// fact's tier into the DRAWER-keyed map with `max`, which would leave `d1`
/// holding Restricted — inherited from `f3` — and the unrelated
/// `f1`/`f2` finding would collapse to a coordinate digest. Nobody
/// would see that happen: over-redaction raises no error, it just
/// quietly empties the surface the typed lane exists to fill.
#[test]
fn unrelated_normal_facts_sharing_a_drawer_are_not_over_redacted() {
    let poisoner = sensitive_fact(
        "f3",
        "Noor Haddad C1",
        "Vireo Systems",
        "d1",
        AdjectiveSensitivity::Restricted,
    );

    let report = run_sweep(
        &[
            fact("f1", "Sarah Chen C0", "Acme Robotics", "d1"),
            fact("f2", "Sarah Chen C0", "Beta Corp", "d2"),
            // Same source drawer as f1, different coordinate — so it
            // never pairs, and its only possible influence is through
            // a shared map key.
            poisoner,
        ],
        &seconds(&[("d1", 500), ("d2", 500)]),
        &normal_drawers(),
        &HashSet::new(),
        &ConflictRuleRegistry::v01(),
        SWEEP_DEFAULT_BUCKET_CAP,
    );

    assert_eq!(report.counts.proven_contradiction, 1);
    let finding = &report.proven[0];
    assert_eq!(
        finding.sensitivity_ceiling_raw,
        AdjectiveSensitivity::Normal.raw_value()
    );
    // Below the digest threshold → the full PROVEN block renders.
    assert!(
        finding.sensitivity_ceiling_raw < AdjectiveSensitivity::Restricted.raw_value()
    );
}
