// codechi:test zit
//! Fixtures SEAM-1..3 and the guards. Minted ids are deterministic:
//! "branch-<plan>" and "drawer-<branchID>-<index>".
use super::*;
use super::support::{origin, plan, FailingSubstrate, FakeSubstrate};
use crate::error::{RecipeError, RecipeRunError, SubstrateError};
use crate::migration_ranking::DisqualifiedCore;

// DoS bounds — over-cap plans / entries are refused before any derive.
#[test]
fn over_cap_plans_returns_too_many_plans() {
    let mut fake = FakeSubstrate::new(&[]);
    let plans: Vec<PlanInput> = (0..=crate::error::MAX_MIGRATION_PLANS)
        .map(|i| plan(&format!("p{i}"), &format!("r{i}"), "000"))
        .collect();
    let err = run_migration_benchmark(&mut fake, &plans, &origin(&[("a", "alpha")]), 0)
        .unwrap_err();
    assert!(
        matches!(err, RecipeRunError::Recipe(RecipeError::TooManyPlans { .. })),
        "expected TooManyPlans, got {err:?}"
    );
}

#[test]
fn over_cap_origin_entries_returns_too_many_entries() {
    let mut fake = FakeSubstrate::new(&[]);
    let entries: Vec<OriginEntry> = (0..=crate::error::MAX_MIGRATION_ORIGIN_ENTRIES)
        .map(|i| OriginEntry { id: format!("e{i}"), content: format!("c{i}") })
        .collect();
    let err = run_migration_benchmark(&mut fake, &[plan("only", "r1", "000")], &entries, 0)
        .unwrap_err();
    assert!(
        matches!(err, RecipeRunError::Recipe(RecipeError::TooManyOriginEntries { .. })),
        "expected TooManyOriginEntries, got {err:?}"
    );
}

// SEAM-1 — clean, two plans: full sequence + tie-break ranking
#[test]
fn seam1_clean_two_plans() {
    let mut fake = FakeSubstrate::new(&[]);
    let report = run_migration_benchmark(
        &mut fake,
        &[plan("flat", "r1", "000"), plan("nested", "r2", "100")],
        &origin(&[("a", "alpha"), ("b", "beta")]),
        0,
    )
    .unwrap();

    assert_eq!(
        fake.calls,
        vec![
            "derive:flat",
            "capture:branch-flat:alpha",
            "capture:branch-flat:beta",
            "benchmark:branch-flat",
            "derive:nested",
            "capture:branch-nested:alpha",
            "capture:branch-nested:beta",
            "benchmark:branch-nested",
        ]
    );
    assert!(report.disqualified.is_empty());
    assert_eq!(
        report
            .rankings
            .iter()
            .map(|r| r.name.as_str())
            .collect::<Vec<_>>(),
        vec!["flat", "nested"]
    );
    assert_eq!(report.winner, Some("flat".to_string()));
    assert_eq!(
        report
            .plan_results
            .iter()
            .map(|p| p.branch_id.as_str())
            .collect::<Vec<_>>(),
        vec!["branch-flat", "branch-nested"]
    );
    assert!((report.plan_results[0].recall_overlap - 1.0).abs() < 1e-6);
}

// SEAM-2 — empty-content entry dropped (never captured) -> disqualified
#[test]
fn seam2_empty_content_dropped() {
    let mut fake = FakeSubstrate::new(&[]);
    let report = run_migration_benchmark(
        &mut fake,
        &[plan("only", "r1", "000")],
        &origin(&[("good", "valid"), ("blank", "   ")]),
        0,
    )
    .unwrap();

    assert_eq!(
        fake.calls,
        vec![
            "derive:only",
            "capture:branch-only:valid",
            "benchmark:branch-only",
            "disqualify:branch-only:silentConceptLoss: lost 1 concept(s): blank",
        ]
    );
    assert!(report.rankings.is_empty());
    assert_eq!(report.winner, None);
    assert_eq!(
        report
            .disqualified
            .iter()
            .map(|d| d.name.as_str())
            .collect::<Vec<_>>(),
        vec!["only"]
    );
    assert_eq!(
        report.disqualified[0].lost_concepts,
        vec!["blank".to_string()]
    );
}

// SEAM-3 — benchmark marks one captured entry unrecallable
#[test]
fn seam3_benchmark_not_found() {
    let mut fake = FakeSubstrate::new(&["beta"]);
    let report = run_migration_benchmark(
        &mut fake,
        &[plan("p", "r1", "000")],
        &origin(&[("a", "alpha"), ("b", "beta")]),
        0,
    )
    .unwrap();

    assert_eq!(
        fake.calls,
        vec![
            "derive:p",
            "capture:branch-p:alpha",
            "capture:branch-p:beta",
            "benchmark:branch-p",
            "disqualify:branch-p:silentConceptLoss: lost 1 concept(s): drawer-branch-p-1",
        ]
    );
    assert!(report.rankings.is_empty());
    assert_eq!(
        report
            .disqualified
            .iter()
            .map(|d| d.name.as_str())
            .collect::<Vec<_>>(),
        vec!["p"]
    );
    // "beta" captured second -> minted id "drawer-branch-p-1".
    assert_eq!(
        report.disqualified[0].lost_concepts,
        vec!["drawer-branch-p-1".to_string()]
    );
}

#[test]
fn empty_plans_throws_before_any_call() {
    let mut fake = FakeSubstrate::new(&[]);
    let err = run_migration_benchmark(&mut fake, &[], &[], 0).unwrap_err();
    assert_eq!(
        err,
        RecipeRunError::Recipe(RecipeError::InsufficientBranches {
            minimum: 1,
            provided: 0
        })
    );
    assert!(fake.calls.is_empty());
}

// A substrate-op failure propagates as RecipeRunError::Substrate.
#[test]
fn substrate_failure_propagates_as_substrate_error() {
    let mut sub = FailingSubstrate;
    let err = run_migration_benchmark(
        &mut sub,
        &[plan("p", "r", "000")],
        &origin(&[("a", "alpha")]),
        0,
    )
    .unwrap_err();
    assert_eq!(
        err,
        RecipeRunError::Substrate(SubstrateError::new("derive_branch", "estate offline"))
    );
}

#[test]
fn duplicate_plan_name_throws_before_any_call() {
    let mut fake = FakeSubstrate::new(&[]);
    let err = run_migration_benchmark(
        &mut fake,
        &[plan("dup", "r1", "000"), plan("dup", "r2", "100")],
        &origin(&[("a", "x")]),
        0,
    )
    .unwrap_err();
    assert_eq!(
        err,
        RecipeRunError::Recipe(RecipeError::DuplicatePlanName("dup".to_string()))
    );
    assert!(fake.calls.is_empty());
}

// The shared reason text (C-13 disqualification), in the vector form that both ports
// assert. The Swift port produces the same string.
#[test]
fn disqualification_reason_matches_contract_vectors() {
    assert_eq!(
        disqualification_reason(&["c2".to_string(), "c9".to_string()]),
        "silentConceptLoss: lost 2 concept(s): c2, c9"
    );
    assert_eq!(
        disqualification_reason(&["x".to_string()]),
        "silentConceptLoss: lost 1 concept(s): x"
    );
}

// DisqualifiedCore::reason is the same text as the free function. It is computed from
// the lost-concept list and is not stored.
#[test]
fn disqualified_core_reason_is_the_shared_text() {
    let core = DisqualifiedCore {
        name: "p".to_string(),
        lost_concepts: vec!["c2".to_string(), "c9".to_string()],
    };
    assert_eq!(core.reason(), "silentConceptLoss: lost 2 concept(s): c2, c9");
}

// The orchestration calls the disqualify seam once per disqualified plan, after
// ranking, with the shared reason. A survivor is never marked.
#[test]
fn disqualify_seam_called_once_per_disqualified_plan_after_ranking() {
    let mut fake = FakeSubstrate::new(&[]).lossy_branch("branch-lossy");
    let report = run_migration_benchmark(
        &mut fake,
        &[plan("lossy", "r1", "000"), plan("clean", "r2", "100")],
        &origin(&[("a", "alpha"), ("b", "beta")]),
        0,
    )
    .unwrap();

    assert_eq!(report.winner, Some("clean".to_string()));
    assert_eq!(report.disqualified.len(), 1);
    assert_eq!(
        fake.calls,
        vec![
            "derive:lossy",
            "capture:branch-lossy:alpha",
            "capture:branch-lossy:beta",
            "benchmark:branch-lossy",
            "derive:clean",
            "capture:branch-clean:alpha",
            "capture:branch-clean:beta",
            "benchmark:branch-clean",
            "disqualify:branch-lossy:silentConceptLoss: lost 2 concept(s): drawer-branch-lossy-0, drawer-branch-lossy-1",
        ]
    );
}

// A failing disqualify seam propagates as RecipeRunError::Substrate.
#[test]
fn disqualify_seam_failure_propagates_as_substrate_error() {
    let mut fake = FakeSubstrate::new(&[]).lossy_branch("branch-p");
    fake.fail_disqualify = true;
    let err = run_migration_benchmark(
        &mut fake,
        &[plan("p", "r1", "000")],
        &origin(&[("a", "alpha")]),
        0,
    )
    .unwrap_err();
    assert_eq!(
        err,
        RecipeRunError::Substrate(SubstrateError::new(
            "disqualify_branch",
            "marker write refused"
        ))
    );
}
