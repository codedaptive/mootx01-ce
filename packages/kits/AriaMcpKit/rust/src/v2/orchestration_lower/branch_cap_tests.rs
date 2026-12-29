// codechi:test rit
//! Tests of migration runs against GeniusLocusKit's active-branch cap.
use cognition_kit::{migration_live::LiveRecipeSubstrate, run_migration_benchmark, OriginEntry, PlanInput, RecipeRunError};
use uuid::Uuid;

use crate::estate_registry::EstateRegistry;
use crate::v2::orchestration::{V2MigrationData, V2OrchestrationFailure, V2OrchestrationProvider};

use super::test_support::{blank_entry, confirm_request, entry, migration_request, plan, TEST_NOW_MILLIS};
use super::SelectedOrchestrationLower;

/// The branch-cap run: 17 uniquely named plans and a blank entry, so every
/// plan is disqualified and each run derives 17 active candidate branches.
fn cap_run(
    lower: &SelectedOrchestrationLower<'_>,
    selected: Uuid,
    run_no: usize,
) -> Result<V2MigrationData, V2OrchestrationFailure> {
    let entries = vec![
        entry(&format!("run{run_no}-e1"), &format!("run {run_no} content one")),
        blank_entry(&format!("run{run_no}-blank")),
    ];
    let plans = (0..17).map(|plan_no| plan(&format!("run{run_no}-plan-{plan_no:02}"))).collect();
    lower.run_migration(migration_request(entries, plans), selected, TEST_NOW_MILLIS)
}

/// V-c. Four no-winner runs of 17 plans each would hold 68 active branches,
/// above the 64 cap, if no candidates were released. Each run's discard-only
/// confirmation releases its candidates before the next run derives, so
/// all four derive.
#[test]
fn four_disqualified_runs_each_released_by_discard_derive_under_the_branch_cap() {
    let registry = EstateRegistry::new_inmemory();
    let lower = SelectedOrchestrationLower::new(&registry);
    let selected = registry.default.estate_id;
    for run_no in 0..4 {
        let data = cap_run(&lower, selected, run_no).expect("the run derives under the branch cap");
        let ids: Vec<Uuid> = data.disqualified.iter().map(|candidate| candidate.branch_id).collect();
        assert_eq!(ids.len(), 17, "run {run_no} must disqualify every plan");
        lower
            .confirm_migration(confirm_request(None, ids), selected, TEST_NOW_MILLIS)
            .expect("the run's disqualified candidates are released");
    }
}

/// Characterization for V-c. The run path never releases candidates, so three
/// runs of 17 hold 51 active branches and the fourth run is refused at the
/// cap. This is the reason each run in the V-c test is followed by its
/// discard-only confirmation.
///
/// The cap is GeniusLocusKit's `check_active_branch_quota`
/// (`genius_locus_kit::branches`, `MAX_ACTIVE_BRANCHES` = 64), which
/// `glk_derive_branch` calls. CognitionKit's `LiveRecipeSubstrate::derive_branch`
/// carries that error as a `derive_branch` substrate error with the
/// `BranchError` debug text. `run_migration` folds every lower error into
/// `LowerUnavailable`, so the fourth run is driven through CognitionKit
/// directly to assert that the cap, and nothing else, refused it.
#[test]
fn four_runs_without_releases_exhaust_the_branch_cap() {
    let registry = EstateRegistry::new_inmemory();
    let lower = SelectedOrchestrationLower::new(&registry);
    let selected = registry.default.estate_id;
    for run_no in 0..3 {
        cap_run(&lower, selected, run_no).expect("runs one to three derive");
    }
    let handle = lower.selected(selected).expect("the selected estate opens");
    let plans: Vec<PlanInput> = (0..17)
        .map(|plan_no| PlanInput {
            name: format!("run3-plan-{plan_no:02}"),
            room: "test-room".to_owned(),
            lattice_code: "000".to_owned(),
            embedding_model_id: "test-model".to_owned(),
            sensitivity: SelectedOrchestrationLower::sensitivity(None).expect("the default sensitivity"),
        })
        .collect();
    let origin = vec![
        OriginEntry { id: "run3-e1".to_owned(), content: "run 3 content one".to_owned() },
        OriginEntry { id: "run3-blank".to_owned(), content: String::new() },
    ];
    let mut coordinator = registry.coord.lock().expect("in-memory coordinator lock");
    let mut substrate = LiveRecipeSubstrate::new(&mut coordinator, handle, TEST_NOW_MILLIS);
    match run_migration_benchmark(&mut substrate, &plans, &origin, TEST_NOW_MILLIS) {
        Err(RecipeRunError::Substrate(error)) => {
            assert_eq!(error.operation, "derive_branch", "{error:?}");
            assert_eq!(
                error.detail,
                format!(
                    "ActiveBranchQuotaExceeded {{ active: {max}, maximum: {max} }}",
                    max = genius_locus_kit::branches::MAX_ACTIVE_BRANCHES
                ),
                "{error:?}"
            );
        }
        other => panic!("the fourth run must be refused at the active-branch cap, got {other:?}"),
    }
}
