// codechi:test rit
// `run_sweep` tests: planted-shape proven counting, F06 accepted supersession,
// F20 fact-order invariance, the fail-closed ceiling and mixed tallies.
// Over 150 lines: the tests of `run_sweep`; the conversion splits a test file only past 300 lines.

use super::test_support::{fact, seconds};
use super::*;
use std::collections::{HashMap, HashSet};

use locus_kit::adjectives::AdjectiveSensitivity;
use substrate_ml::conflict_projection::{ConflictOutcomeKind, ConflictRuleRegistry};

/// Planted shape: same coordinate, different enum values, same event
/// time → proven: 1 with full finding detail.
#[test]
fn planted_shape_is_proven() {
    let facts = vec![
        fact("f1", "Sarah Chen C0", "Acme Robotics", "d1"),
        fact("f2", "Sarah Chen C0", "Beta Corp", "d2"),
    ];
    let report = run_sweep(
        &facts,
        &seconds(&[("d1", 500), ("d2", 500)]),
        // Real tiers, not arbitrary integers: only a defined tier
        // exercises the ceiling the proposal loop compares against.
        &seconds(&[
            ("d1", AdjectiveSensitivity::Normal.raw_value()),
            ("d2", AdjectiveSensitivity::Restricted.raw_value()),
        ]),
        &HashSet::new(),
        &ConflictRuleRegistry::v01(),
        SWEEP_DEFAULT_BUCKET_CAP,
    );
    assert_eq!(report.pairs_evaluated, 1);
    assert_eq!(report.counts.proven_contradiction, 1);
    assert_eq!(report.proven.len(), 1);
    let finding = &report.proven[0];
    assert_eq!(finding.outcome.kind, ConflictOutcomeKind::ProvenContradiction);
    // Ceiling is the MAX over both axes of both endpoints. These
    // facts carry no adjective bitmap, so both read Normal and the
    // more sensitive DRAWER — d2's restricted tier — is what wins.
    assert_eq!(
        finding.sensitivity_ceiling_raw,
        AdjectiveSensitivity::Restricted.raw_value()
    );
    // And that is above the ceiling the proposal loop enforces, so
    // this finding is provable but not proposable.
    assert!(finding.sensitivity_ceiling_raw > AdjectiveSensitivity::Elevated.raw_value());
    assert_eq!(
        finding.outcome.source_drawer_ids,
        vec!["d1".to_string(), "d2".to_string()]
    );
}

/// F06 — an accepted supersedes tunnel between the source drawers
/// converts the same pair to HistoricalSuccession.
#[test]
fn f06_accepted_supersession_is_historical() {
    let facts = vec![
        fact("f1", "Sarah Chen C0", "Acme Robotics", "d1"),
        fact("f2", "Sarah Chen C0", "Beta Corp", "d2"),
    ];
    let mut accepted = HashSet::new();
    accepted.insert(pair_key("d2", "d1")); // insertion order must not matter
    let report = run_sweep(
        &facts,
        &seconds(&[("d1", 500), ("d2", 500)]),
        &HashMap::new(),
        &accepted,
        &ConflictRuleRegistry::v01(),
        SWEEP_DEFAULT_BUCKET_CAP,
    );
    assert_eq!(report.counts.proven_contradiction, 0);
    assert_eq!(report.counts.historical_succession, 1);
    assert_eq!(report.historical.len(), 1);
    assert_eq!(
        report.historical[0].outcome.kind,
        ConflictOutcomeKind::HistoricalSuccession
    );
}

/// F20 at sweep level — reversing fact order changes nothing about
/// the result identities.
#[test]
fn f20_fact_order_cannot_change_result_ids() {
    let a = fact("f1", "Sarah Chen C0", "Acme Robotics", "d1");
    let b = fact("f2", "Sarah Chen C0", "Beta Corp", "d2");
    let times = seconds(&[("d1", 500), ("d2", 500)]);
    let reg = ConflictRuleRegistry::v01();
    let fwd = run_sweep(
        &[a.clone(), b.clone()],
        &times,
        &HashMap::new(),
        &HashSet::new(),
        &reg,
        SWEEP_DEFAULT_BUCKET_CAP,
    );
    let rev = run_sweep(
        &[b, a],
        &times,
        &HashMap::new(),
        &HashSet::new(),
        &reg,
        SWEEP_DEFAULT_BUCKET_CAP,
    );
    assert_eq!(fwd.proven.len(), 1);
    assert_eq!(rev.proven.len(), 1);
    assert_eq!(fwd.proven[0].outcome.result_id, rev.proven[0].outcome.result_id);
}

/// An endpoint whose sensitivity could not be resolved yields
/// the MAXIMUM ceiling, not Normal. That is the value the proposal gate
/// reads, so a hydration gap can no longer produce a proposal for a row
/// of unknown sensitivity.
///
/// Asserted at the pure core rather than end-to-end on purpose: in the
/// coordinator seam a drawer that fails to hydrate also fails the
/// proposal loop's endpoint-resolution guard, so an end-to-end test
/// would pass for the wrong reason and could not distinguish a
/// fail-closed ceiling from a fail-open one.
#[test]
fn unresolved_endpoint_sensitivity_fails_closed() {
    let facts = vec![
        fact("f1", "Sarah Chen C0", "Acme Robotics", "d1"),
        fact("f2", "Sarah Chen C0", "Beta Corp", "d2"),
    ];
    let times = seconds(&[("d1", 500), ("d2", 500)]);
    let reg = ConflictRuleRegistry::v01();
    let secret_raw = AdjectiveSensitivity::Secret.raw_value();

    // Neither endpoint resolvable.
    let both = run_sweep(
        &facts,
        &times,
        &HashMap::new(),
        &HashSet::new(),
        &reg,
        SWEEP_DEFAULT_BUCKET_CAP,
    );
    assert_eq!(both.proven.len(), 1);
    assert_eq!(both.proven[0].sensitivity_ceiling_raw, secret_raw);

    // One resolvable NORMAL endpoint must not pull the ceiling down —
    // the unresolved side still dominates the MAX.
    let one = run_sweep(
        &facts,
        &times,
        &seconds(&[("d1", AdjectiveSensitivity::Normal.raw_value())]),
        &HashSet::new(),
        &reg,
        SWEEP_DEFAULT_BUCKET_CAP,
    );
    assert_eq!(one.proven[0].sensitivity_ceiling_raw, secret_raw);
    assert!(one.proven[0].sensitivity_ceiling_raw > AdjectiveSensitivity::Elevated.raw_value());
}

/// Mixed outcomes tally into the additive count lines; agreement and
/// unknown-vs-known review are counted, not detailed.
#[test]
fn mixed_outcomes_tally() {
    let facts = vec![
        // Agreement pair (same value, different drawers).
        fact("f1", "Sarah Chen C0", "Acme Robotics", "d1"),
        fact("f2", "Sarah Chen C0", "Acme Robotics", "d2"),
        // Candidate-review pair (known vs unknown validity).
        fact("f3", "Noor Haddad C1", "Beta Corp", "d3"),
        fact("f4", "Noor Haddad C1", "Vireo Systems", "d4"),
    ];
    let report = run_sweep(
        &facts,
        // d4 has no event time → unknown validity → review.
        &seconds(&[("d1", 500), ("d2", 500), ("d3", 500)]),
        &HashMap::new(),
        &HashSet::new(),
        &ConflictRuleRegistry::v01(),
        SWEEP_DEFAULT_BUCKET_CAP,
    );
    assert_eq!(report.pairs_evaluated, 2);
    assert_eq!(report.counts.agreement, 1);
    assert_eq!(report.counts.candidate_review, 1);
    assert_eq!(report.counts.proven_contradiction, 0);
    assert!(report.proven.is_empty());
}
