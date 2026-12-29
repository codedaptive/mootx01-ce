// codechi:test rit
use std::sync::Mutex;
use serving_lib::JsonValue;
use aria_mcp::v2::orchestration::*;
use uuid::Uuid;

use super::support::{args, id, BRANCH, LOSER};

const ESTATE: &str = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa";
const MEMORY: &str = "dddddddd-dddd-4ddd-8ddd-dddddddddddd";
/// A fixed dispatch instant (epoch ms) the service hands every provider method.
const NOW_MILLIS: i64 = 1_760_000_000_000;

#[derive(Default)]
struct Provider { calls: Mutex<Vec<V2OrchestrationOperation>>, instants: Mutex<Vec<i64>> }
impl V2OrchestrationProvider for Provider {
    fn synthesize(&self, _: V2SynthesizeRequest, _: Uuid, now_millis: i64) -> Result<V2SynthesisData, V2OrchestrationFailure> {
        self.calls.lock().unwrap().push(V2OrchestrationOperation::Synthesize);
        self.instants.lock().unwrap().push(now_millis);
        Ok(V2SynthesisData { summary: "grounded".to_owned(), cues: Some(vec!["grounded".to_owned()]), results: vec![V2CompactMemory { memory_id: id(MEMORY), subject: None, event_time: None, score: None, provenance: None, context: None, excerpt: Some("grounded excerpt".to_owned()) }] })
    }
    fn run_migration(&self, _: V2RunMigrationRequest, _: Uuid, now_millis: i64) -> Result<V2MigrationData, V2OrchestrationFailure> {
        self.calls.lock().unwrap().push(V2OrchestrationOperation::RunMigration);
        self.instants.lock().unwrap().push(now_millis);
        Ok(V2MigrationData { reports: vec![], winner_branch_id: Some(id(BRANCH)), winner_plan_name: Some("flat".to_owned()), rankings: vec![], disqualified: vec![] })
    }
    fn confirm_migration(&self, request: V2ConfirmMigrationRequest, _: Uuid, now_millis: i64) -> Result<V2MigrationConfirmationData, V2OrchestrationFailure> {
        self.calls.lock().unwrap().push(V2OrchestrationOperation::ConfirmMigration);
        self.instants.lock().unwrap().push(now_millis);
        let status = if request.winner_branch_id.is_some() { "promoted" } else { "discarded" };
        Ok(V2MigrationConfirmationData { status, promoted_branch_id: request.winner_branch_id, discarded_branch_ids: request.discard_branch_ids.clone(), discard_outcomes: request.discard_branch_ids.into_iter().map(|branch_id| V2DiscardOutcome { branch_id, status: V2DiscardOutcomeStatus::Discarded }).collect() })
    }
    fn federated_search(&self, _: V2FederatedSearchRequest, selected: Uuid, now_millis: i64) -> Result<V2FederatedSearchData, V2OrchestrationFailure> {
        self.calls.lock().unwrap().push(V2OrchestrationOperation::FederatedSearch);
        self.instants.lock().unwrap().push(now_millis);
        Ok(V2FederatedSearchData { source_estate_id: id("eeeeeeee-eeee-4eee-8eee-eeeeeeeeeeee"), requester_estate_id: selected, grant_id: id("ffffffff-ffff-4fff-8fff-ffffffffffff"), results: vec![V2CompactMemory { memory_id: id(MEMORY), subject: None, event_time: None, score: None, provenance: None, context: None, excerpt: Some("federated excerpt".to_owned()) }] })
    }
}

/// R-139: the service forwards the caller's dispatch instant to every provider
/// method unchanged; the provider never chooses its own `now`.
#[test]
fn service_forwards_the_dispatch_instant_to_every_provider_method() {
    let service = V2OrchestrationService::new(id(ESTATE), Provider::default());
    let synth = V2SynthesizeRequest::decode(&args([("query", JsonValue::String("grounded".to_owned()))])).unwrap();
    service.synthesize(synth, NOW_MILLIS).unwrap();
    let run = V2RunMigrationRequest::decode(&args([
        ("corpusName", JsonValue::String("fixture".to_owned())),
        ("entries", JsonValue::Array(vec![args([("id", JsonValue::String("one".to_owned())), ("content", JsonValue::String("fixture".to_owned()))])])),
        ("plans", JsonValue::Array(vec![args([("name", JsonValue::String("flat".to_owned())), ("room", JsonValue::String("Planning".to_owned())), ("latticeCode", JsonValue::String("001".to_owned())), ("embeddingModelID", JsonValue::String("fixture".to_owned()))])])),
    ])).unwrap();
    service.run_migration(run, NOW_MILLIS + 1).unwrap();
    service.confirm_migration(V2ConfirmMigrationRequest { winner_branch_id: Some(id(BRANCH)), discard_branch_ids: vec![], estate_id: None }, NOW_MILLIS + 2).unwrap();
    service.federated_search(V2FederatedSearchRequest { requester_estate_id: None, filter: None, limit: None, ordering: None, hydration_level: None }, NOW_MILLIS + 3).unwrap();
    assert_eq!(*service.provider().instants.lock().unwrap(), vec![NOW_MILLIS, NOW_MILLIS + 1, NOW_MILLIS + 2, NOW_MILLIS + 3]);
}

#[test]
fn migration_run_never_auto_confirms_and_keeps_branch_identity() {
    let provider = Provider::default();
    let service = V2OrchestrationService::new(id(ESTATE), provider);
    let request = V2RunMigrationRequest::decode(&args([
        ("corpusName", JsonValue::String("fixture".to_owned())),
        ("entries", JsonValue::Array(vec![args([("id", JsonValue::String("one".to_owned())), ("content", JsonValue::String("fixture".to_owned()))])])),
        ("plans", JsonValue::Array(vec![args([("name", JsonValue::String("flat".to_owned())), ("room", JsonValue::String("Planning".to_owned())), ("latticeCode", JsonValue::String("001".to_owned())), ("embeddingModelID", JsonValue::String("fixture".to_owned()))])])),
    ])).unwrap();
    let output = service.run_migration(request, NOW_MILLIS).unwrap();
    assert_eq!(output.winner_branch_id, Some(id(BRANCH)));
    assert_eq!(*service.provider().calls.lock().unwrap(), vec![V2OrchestrationOperation::RunMigration]);
}

#[test]
fn confirmation_exposes_only_verified_cleanup_outcomes() {
    let service = V2OrchestrationService::new(id(ESTATE), Provider::default());
    let output = service.confirm_migration(V2ConfirmMigrationRequest { winner_branch_id: Some(id(BRANCH)), discard_branch_ids: vec![id(LOSER)], estate_id: None }, NOW_MILLIS).unwrap();
    assert_eq!(output.promoted_branch_id, Some(id(BRANCH)));
    assert_eq!(output.discarded_branch_ids, vec![id(LOSER)]);
    assert_eq!(output.discard_outcomes[0].status, V2DiscardOutcomeStatus::Discarded);

    let invalid = V2MigrationConfirmationData { status: "promoted", promoted_branch_id: Some(id(BRANCH)), discarded_branch_ids: vec![id(LOSER)], discard_outcomes: vec![V2DiscardOutcome { branch_id: id(LOSER), status: V2DiscardOutcomeStatus::Failed }] };
    assert_eq!(invalid.verify(), Err(V2OrchestrationFailure::UnverifiedCleanup));
}

/// V-b at the service boundary. A discard-only receipt carries no promoted
/// branch and verifies when every named outcome is a completed discard.
#[test]
fn discard_only_receipt_verifies_without_a_promoted_branch() {
    let service = V2OrchestrationService::new(id(ESTATE), Provider::default());
    let output = service.confirm_migration(V2ConfirmMigrationRequest { winner_branch_id: None, discard_branch_ids: vec![id(LOSER)], estate_id: None }, NOW_MILLIS).unwrap();
    assert_eq!(output.promoted_branch_id, None);
    assert_eq!(output.discarded_branch_ids, vec![id(LOSER)]);
    assert_eq!(output.discard_outcomes[0].status, V2DiscardOutcomeStatus::Discarded);
}

/// A discard-only receipt that names a branch whose discard did not complete is
/// refused, as a promotion receipt with an unverified outcome already is.
#[test]
fn discard_only_receipt_with_an_unverified_outcome_is_refused() {
    let invalid = V2MigrationConfirmationData { status: "discarded", promoted_branch_id: None, discarded_branch_ids: vec![id(LOSER)], discard_outcomes: vec![V2DiscardOutcome { branch_id: id(LOSER), status: V2DiscardOutcomeStatus::Failed }] };
    assert_eq!(invalid.verify(), Err(V2OrchestrationFailure::UnverifiedCleanup));
}

#[test]
fn federation_binds_requester_to_selected_estate() {
    let service = V2OrchestrationService::new(id(ESTATE), Provider::default());
    let output = service.federated_search(V2FederatedSearchRequest { requester_estate_id: Some(id(ESTATE)), filter: None, limit: None, ordering: None, hydration_level: None }, NOW_MILLIS).unwrap();
    assert_eq!(output.requester_estate_id, id(ESTATE));
    assert_eq!(output.results[0].memory_id, id(MEMORY));
    assert_eq!(service.federated_search(V2FederatedSearchRequest { requester_estate_id: Some(id("eeeeeeee-eeee-4eee-8eee-eeeeeeeeeeee")), filter: None, limit: None, ordering: None, hydration_level: None }, NOW_MILLIS), Err(V2OrchestrationFailure::EstateUnavailable));
}
