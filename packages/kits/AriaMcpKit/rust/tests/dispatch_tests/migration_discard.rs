// codechi:test rit
//! confirm_migration discard-only confirmation and refusal of won or disqualified branches.

use std::collections::BTreeMap;

use crate::test_support::SelectedV2Session;
use crate::dispatch_support::{is_success, selected_data};
use super::support::{content_text, is_tool_error};

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::JsonValue;

// Discard-only confirmation and the by-id terminal-loser refusal, through the
// dispatch entry point. The refusals are the typed `orchestration_unavailable`
// envelope; a confirmation refusal carries CognitionKit's action text verbatim
// and `retryable: false`, so the same call is not retried.

use genius_locus_kit::branches::BranchStatus;

/// One migration run through the dispatch entry point. Returns the whole result.
fn migration_run(
    session: &SelectedV2Session,
    entries: serde_json::Value,
    plans: serde_json::Value,
) -> serde_json::Value {
    let mut a: BTreeMap<String, JsonValue> = BTreeMap::new();
    a.insert("corpusName".into(), JsonValue::try_from(serde_json::json!("test-corpus")).unwrap());
    a.insert("entries".into(), JsonValue::try_from(entries).unwrap());
    a.insert("plans".into(), JsonValue::try_from(plans).unwrap());
    let result = session.call("moot_migration_run", &a)
        .expect("moot_migration_run must not throw");
    assert!(is_success(&result), "run must succeed; got: {result:?}");
    result
}

/// A plan in the shape the run decoder accepts. Names differ per candidate.
fn migration_plan(name: &str) -> serde_json::Value {
    serde_json::json!({
        "name": name,
        "room": "test-room",
        "latticeCode": "000",
        "embeddingModelID": "test-model"
    })
}

/// Entries whose plans all come out disqualified. The blank entry has empty
/// content, which the partition drops, so every plan loses that concept and the
/// run names no winner.
fn blank_entries(tag: &str) -> serde_json::Value {
    serde_json::json!([
        { "id": format!("{tag}-e1"), "content": format!("{tag} content one") },
        { "id": format!("{tag}-blank"), "content": "" }
    ])
}

/// Entries with one clean corpus entry, so a run names a winner.
fn clean_entries(tag: &str) -> serde_json::Value {
    serde_json::json!([
        { "id": format!("{tag}-e1"), "content": format!("{tag} content one") }
    ])
}

/// The winner branch id a clean run reports.
fn winner_of(result: &serde_json::Value) -> String {
    selected_data(result)["winner_branch_id"].as_str()
        .expect("a clean run must name its winner branch")
        .to_owned()
}

/// The disqualified branch ids a run reports, in the order it reports them.
fn disqualified_ids(result: &serde_json::Value) -> Vec<String> {
    selected_data(result)["disqualified"].as_array()
        .expect("a run must report its disqualified candidates")
        .iter()
        .map(|candidate| candidate["branch_id"].as_str()
            .expect("each disqualified candidate carries a branch id")
            .to_owned())
        .collect()
}

/// Confirmation arguments. The winner key is omitted when `winner` is `None`.
fn confirm_args(winner: Option<&str>, discards: &[String]) -> BTreeMap<String, JsonValue> {
    let mut a: BTreeMap<String, JsonValue> = BTreeMap::new();
    if let Some(winner) = winner {
        a.insert("winner_branch_id".into(), JsonValue::try_from(serde_json::json!(winner)).unwrap());
    }
    a.insert("discard_branch_ids".into(), JsonValue::try_from(serde_json::json!(discards)).unwrap());
    a
}

/// The lifecycle status of a branch in the session's estate, or `None` if the
/// estate holds no such branch.
fn branch_status(session: &SelectedV2Session, branch_id: &str) -> Option<BranchStatus> {
    let id = uuid::Uuid::parse_str(branch_id).expect("branch id must be a UUID");
    let coordinator = session.coord.lock().expect("in-memory coordinator lock");
    coordinator.branch_handle_for(id).map(|branch| branch.status())
}

/// The error envelope of a tool result that is a typed refusal.
fn refusal_error(result: &serde_json::Value) -> &serde_json::Value {
    assert!(is_tool_error(result), "a refusal must be a tool error: {result:?}");
    &result["structuredContent"]["error"]
}

/// V-a. A promotion may not discard a branch that already won. The refusal is the
/// typed envelope carrying CognitionKit's action text, not retryable, and neither
/// branch changes state.
#[test]
fn confirm_migration_refuses_to_discard_a_branch_already_won() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let first = winner_of(&migration_run(&session, clean_entries("v-a-one"), serde_json::json!([migration_plan("plan-alpha")])));
    let promoted = session.call("moot_migration_confirm", &confirm_args(Some(&first), &[]))
        .expect("the first winner promotes");
    assert!(is_success(&promoted), "{promoted:?}");

    let second = winner_of(&migration_run(&session, clean_entries("v-a-two"), serde_json::json!([migration_plan("plan-beta")])));
    let result = session.call("moot_migration_confirm", &confirm_args(Some(&second), std::slice::from_ref(&first)))
        .expect("a refused confirmation is an operational refusal, not a transport fault");
    let error = refusal_error(&result);
    assert_eq!(error["code"], "orchestration_unavailable", "{result:?}");
    assert_eq!(error["message"].as_str(), Some(format!("discard branch {first} in terminal status won").as_str()), "{result:?}");
    assert_eq!(error["retryable"], serde_json::json!(false), "{result:?}");
    assert_eq!(branch_status(&session, &second), Some(BranchStatus::Active));
    assert_eq!(branch_status(&session, &first), Some(BranchStatus::Won));
}

/// V-b. A run with no winner leaves its disqualified candidates active. A
/// discard-only confirmation releases them, reports `discarded` with no promoted
/// branch, and a repeat reports every outcome as `already_discarded`.
#[test]
fn discard_only_confirm_releases_disqualified_candidates() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let run = migration_run(&session, blank_entries("v-b"), serde_json::json!([migration_plan("plan-alpha")]));
    assert!(selected_data(&run)["winner_branch_id"].is_null(), "a run with only disqualified plans names no winner: {run:?}");
    let ids = disqualified_ids(&run);
    assert_eq!(ids.len(), 1, "the blank entry disqualifies the single plan: {run:?}");
    assert_eq!(branch_status(&session, &ids[0]), Some(BranchStatus::Active));

    let result = session.call("moot_migration_confirm", &confirm_args(None, &ids))
        .expect("discard-only confirmation must not throw");
    assert!(is_success(&result), "{result:?}");
    let data = selected_data(&result);
    assert_eq!(data["status"], "discarded", "{result:?}");
    assert!(data.get("promoted_branch_id").is_none(), "a discard-only reply names no promoted branch: {result:?}");
    assert!(data.get("discarded_branch_ids").is_none(), "{result:?}");
    assert_eq!(data["discard_outcomes"], serde_json::json!([{"branch_id": ids[0], "status": "discarded"}]));
    assert_eq!(content_text(&result), "moot_migration_confirm completed.");
    for outcome in data["discard_outcomes"].as_array().expect("outcomes are an array") {
        assert_eq!(outcome["status"], "discarded", "{result:?}");
    }
    assert_eq!(branch_status(&session, &ids[0]), Some(BranchStatus::Discarded));

    let repeated = session.call("moot_migration_confirm", &confirm_args(None, &ids))
        .expect("repeated discard-only confirmation must not throw");
    assert!(is_success(&repeated), "{repeated:?}");
    let repeated_data = selected_data(&repeated);
    assert_eq!(repeated_data["status"], "discarded", "{repeated:?}");
    assert!(repeated_data.get("discarded_branch_ids").is_none(), "{repeated:?}");
    assert_eq!(repeated_data["discard_outcomes"], serde_json::json!([{"branch_id": ids[0], "status": "already_discarded"}]));
    for outcome in repeated_data["discard_outcomes"].as_array().expect("outcomes are an array") {
        assert_eq!(outcome["status"], "already_discarded", "{repeated:?}");
    }
}

/// V-b2. A discard-only confirmation refuses an active branch that no
/// disqualification marks. With several refused ids, the first in sorted order is
/// named, and nothing is discarded. Canonical lowercase UUID strings sort in the
/// same order as their bytes, so the string minimum is the sorted first id.
#[test]
fn discard_only_confirm_refuses_an_active_branch_and_names_the_first_sorted_id() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let a = winner_of(&migration_run(&session, clean_entries("v-b2-one"), serde_json::json!([migration_plan("plan-alpha")])));
    let b = winner_of(&migration_run(&session, clean_entries("v-b2-two"), serde_json::json!([migration_plan("plan-beta")])));
    let first_sorted = std::cmp::min(a.clone(), b.clone());

    let result = session.call("moot_migration_confirm", &confirm_args(None, &[b.clone(), a.clone()]))
        .expect("a refused confirmation is an operational refusal, not a transport fault");
    let error = refusal_error(&result);
    assert_eq!(error["code"], "orchestration_unavailable", "{result:?}");
    assert_eq!(error["message"].as_str(), Some(format!("discard branch {first_sorted} that is not disqualified").as_str()), "{result:?}");
    assert_eq!(error["retryable"], serde_json::json!(false), "{result:?}");
    assert_eq!(branch_status(&session, &a), Some(BranchStatus::Active));
    assert_eq!(branch_status(&session, &b), Some(BranchStatus::Active));
}

/// V-b3. A discard-only confirmation is all or nothing at the ARIA surface. The
/// listed ids are a disqualified branch D and an id the estate does not hold. The
/// unknown id `ffffffff-...` sorts after every canonical UUID, so a
/// discard-as-you-go implementation would release D before it reached the refused
/// id. The refusal names the unknown id, and D stays Active and disqualified.
#[test]
fn discard_only_confirm_refused_later_id_leaves_an_earlier_discardable_branch_unchanged() {
    const UNKNOWN: &str = "ffffffff-ffff-4fff-bfff-ffffffffffff";
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let run = migration_run(&session, blank_entries("v-b3"), serde_json::json!([migration_plan("plan-alpha")]));
    assert!(selected_data(&run)["winner_branch_id"].is_null(), "a run with only disqualified plans names no winner: {run:?}");
    let ids = disqualified_ids(&run);
    assert_eq!(ids.len(), 1, "the blank entry disqualifies the single plan: {run:?}");
    let discardable = ids[0].clone();
    assert!(discardable.as_str() < UNKNOWN, "the unknown id must sort after the discardable id");

    let result = session.call("moot_migration_confirm", &confirm_args(None, &[discardable.clone(), UNKNOWN.to_owned()]))
        .expect("a refused confirmation is an operational refusal, not a transport fault");
    let error = refusal_error(&result);
    assert_eq!(error["code"], "orchestration_unavailable", "{result:?}");
    assert_eq!(error["message"].as_str(), Some(format!("discard unknown branch {UNKNOWN}").as_str()), "{result:?}");
    assert_eq!(error["retryable"], serde_json::json!(false), "{result:?}");
    assert_eq!(branch_status(&session, &discardable), Some(BranchStatus::Active), "a refused discard leaves every branch unchanged");
    let id = uuid::Uuid::parse_str(&discardable).expect("branch id must be a UUID");
    let coordinator = session.coord.lock().expect("in-memory coordinator lock");
    assert!(
        coordinator.branch_handle_for(id).expect("the branch still exists").is_disqualified(),
        "a refused discard leaves the disqualification marker in place"
    );
}

/// V-c. Four no-winner runs derive one more than the active-branch cap in total.
/// Without releases the fourth run exceeds that cap; discard-only confirmations
/// release each run's candidates, so all four derive.
// slow: four runs derive 65 candidates in total, one more than MAX_ACTIVE_BRANCHES (64), while releases keep the active count under it (3.3 s solo).
#[test]
fn four_no_winner_runs_each_released_by_discard_all_derive() {
    // Branch release, not semantic recall or charter copying, is the subject.
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let total = genius_locus_kit::branches::MAX_ACTIVE_BRANCHES + 1;
    for run_no in 0..4 {
        let plan_count = total / 4 + usize::from(run_no < total % 4);
        let plans: Vec<serde_json::Value> = (0..plan_count)
            .map(|plan_no| migration_plan(&format!("run{run_no}-plan-{plan_no:02}")))
            .collect();
        let run = migration_run(&session, blank_entries(&format!("v-c-{run_no}")), serde_json::Value::Array(plans));
        assert!(selected_data(&run)["winner_branch_id"].is_null(), "run {run_no} names no winner: {run:?}");
        let ids = disqualified_ids(&run);
        assert_eq!(ids.len(), plan_count, "run {run_no} must disqualify every plan: {run:?}");
        let released = session.call("moot_migration_confirm", &confirm_args(None, &ids))
            .expect("the run's discard-only confirmation must not throw");
        assert!(is_success(&released), "run {run_no} must release its candidates: {released:?}");
        assert_eq!(selected_data(&released)["status"], "discarded", "run {run_no}: {released:?}");
    }
}

/// V-e. A disqualified branch is Active, so it passes the lifecycle pre-check. The
/// lower refuses its promotion as a disqualified branch, and the wire answer is the
/// fixed retryable envelope.
#[test]
fn confirm_migration_with_a_disqualified_winner_is_orchestration_unavailable() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let run = migration_run(&session, blank_entries("v-e"), serde_json::json!([migration_plan("plan-alpha")]));
    let mut ids = disqualified_ids(&run);
    let marked = ids.remove(0);
    let result = session.call("moot_migration_confirm", &confirm_args(Some(&marked), &[]))
        .expect("a refused promotion is an operational refusal, not a transport fault");
    let error = refusal_error(&result);
    assert_eq!(error["code"], "orchestration_unavailable", "{result:?}");
    assert_eq!(error["message"], "The selected typed orchestration operation is unavailable.", "{result:?}");
    assert_eq!(error["retryable"], serde_json::json!(true), "{result:?}");
}

/// V-a, winner side. A by-id confirmation whose winner already won is refused as a
/// terminal branch: the fixed retryable envelope, and neither the named winner nor
/// the listed discard changes state.
#[test]
fn confirm_migration_with_a_won_winner_is_orchestration_unavailable_and_changes_nothing() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let won = winner_of(&migration_run(&session, clean_entries("v-a-won-one"), serde_json::json!([migration_plan("plan-alpha")])));
    let promoted = session.call("moot_migration_confirm", &confirm_args(Some(&won), &[]))
        .expect("the first winner promotes");
    assert!(is_success(&promoted), "{promoted:?}");
    let active = winner_of(&migration_run(&session, clean_entries("v-a-won-two"), serde_json::json!([migration_plan("plan-beta")])));

    let result = session.call("moot_migration_confirm", &confirm_args(Some(&won), std::slice::from_ref(&active)))
        .expect("a refused promotion is an operational refusal, not a transport fault");
    let error = refusal_error(&result);
    assert_eq!(error["code"], "orchestration_unavailable", "{result:?}");
    assert_eq!(error["message"], "The selected typed orchestration operation is unavailable.", "{result:?}");
    assert_eq!(error["retryable"], serde_json::json!(true), "{result:?}");
    assert_eq!(branch_status(&session, &won), Some(BranchStatus::Won));
    assert_eq!(branch_status(&session, &active), Some(BranchStatus::Active));
}
