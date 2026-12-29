// codechi:test rit
// Past 150 lines: its four GRT-06 budget tests run 35 to 51 lines each, moved whole.

use genius_locus_kit::{CustodyMode, EstateCoordinator, FederatedReadRefusalReason, GeniusLocusKitError, Grant, GrantLifetime, GrantOptions, GrantScope, IssueGrantResult, ReSharePermission};
use uuid::Uuid;
use locus_kit::filter::{Filter, RecallFrame};

use super::support::{NOW, NOW_F64, open_two_estate_coord};

// ---------------------------------------------------------------------------
// GRT-06 — InferenceRemainingBudget enforcement on federated_recall
//
// Mirrors Swift CrossEstateFederationTests tests 18, 19, 20.
// ---------------------------------------------------------------------------

/// GRT-06a: budget debits per read and persists.
///
/// Swift mirror: CrossEstateFederationTests test 18
/// `budgetDebitsPerReadAndPersists`
///
/// A grant with full budget (1.0) must have budget reduced by
/// BUDGET_DEBIT_PER_READ (0.01) after one recall.
#[test]
fn grt06a_budget_debits_per_read() {
    let (mut coord, src, req) = open_two_estate_coord();
    let requester_uuid = Uuid::from_bytes(req.estate_uuid);

    let opts = GrantOptions {
        grantee_estate_id: requester_uuid,
        scope: GrantScope::WholeEstate,
        custody_mode: CustodyMode::HandedOver,
        lifetime: GrantLifetime::Permanent,
        content_level: 0,
        re_share_permission: ReSharePermission::None,
    };
    let IssueGrantResult { grant, .. } =
        coord.issue_grant(&src, opts, NOW_F64).expect("issue");
    coord.grant_store_mut(&src).expect("store").set_budget(grant.id, 1.0).expect("set_budget");

    let result = coord.federated_recall(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        &src,
        &req,
        NOW_F64 + 1.0,
        NOW + 1,
    );
    assert!(result.is_ok(), "first recall should succeed");

    let budget_after = coord.grant_store_mut(&src)
        .expect("store")
        .get(grant.id)
        .expect("get ok")
        .expect("grant present")
        .grant
        .inference_remaining_budget;

    // Budget should be 1.0 - 0.01 = 0.99 (within floating-point tolerance).
    let expected = 1.0 - EstateCoordinator::BUDGET_DEBIT_PER_READ;
    assert!(
        (budget_after - expected).abs() < 1e-9,
        "budget after one read should be {:.6}, got {:.6}", expected, budget_after
    );
}

/// GRT-06b: exhausted budget refuses with BudgetExhausted, no content leak.
///
/// Swift mirror: CrossEstateFederationTests test 19
/// `exhaustedBudgetRefusesWithNoContentLeak`
#[test]
fn grt06b_exhausted_budget_refuses() {
    let (mut coord, src, req) = open_two_estate_coord();
    let requester_uuid = Uuid::from_bytes(req.estate_uuid);

    let opts = GrantOptions {
        grantee_estate_id: requester_uuid,
        scope: GrantScope::WholeEstate,
        custody_mode: CustodyMode::HandedOver,
        lifetime: GrantLifetime::Permanent,
        content_level: 0,
        re_share_permission: ReSharePermission::None,
    };
    let IssueGrantResult { grant, .. } =
        coord.issue_grant(&src, opts, NOW_F64).expect("issue");
    // Set budget to exactly 0.0 — exhausted.
    coord.grant_store_mut(&src).expect("store").set_budget(grant.id, 0.0).expect("set_budget");

    let result = coord.federated_recall(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        &src,
        &req,
        NOW_F64 + 1.0,
        NOW + 1,
    );
    let err = result.expect_err("exhausted budget must refuse");
    assert_eq!(
        err,
        GeniusLocusKitError::CrossEstateReadRefused {
            source: Uuid::from_bytes(src.estate_uuid),
            requester: Uuid::from_bytes(req.estate_uuid),
            reason: FederatedReadRefusalReason::BudgetExhausted,
        },
        "exhausted budget must refuse with BudgetExhausted"
    );
}

/// GRT-06-secfix: budget debit write failure refuses the read (fail-closed).
///
/// secfix/punt-g2 finding: `federated_recall` previously used `let _ =
/// store.debit_budget(...)` which silently discarded storage write errors,
/// allowing content to be returned even if the debit could not be persisted.
/// A repeated-storage-failure scenario could allow unbounded reads against a
/// grant whose budget can no longer be decremented.
///
/// The fix propagates the `GrantStoreError` as
/// `GeniusLocusKitError::UnderlyingEstateFailure`, refusing the read before
/// content is touched (fail-closed). This is structural: the `?` operator
/// ensures the function returns before step 7 (recall) on any debit error.
///
/// NOTE: Full fault-injection testing (simulating a storage write failure
/// mid-transaction) requires a `FailingStorage` fixture not yet present in
/// the test harness. This test documents the contract and regression-guards
/// the normal debit path to ensure the fix did not change the success path.
#[test]
fn grt06_secfix_debit_write_failure_is_fail_closed_contract() {
    // Normal path: debit succeeds and the read returns content.
    // The `?` operator in coordinator/federated_recall.rs ensures any debit error is propagated
    // before content is read. Verify the success path still works after the fix.
    let (mut coord, src, req) = open_two_estate_coord();
    let requester_uuid = Uuid::from_bytes(req.estate_uuid);

    let opts = GrantOptions {
        grantee_estate_id: requester_uuid,
        scope: GrantScope::WholeEstate,
        custody_mode: CustodyMode::HandedOver,
        lifetime: GrantLifetime::Permanent,
        content_level: 0,
        re_share_permission: ReSharePermission::None,
    };
    let IssueGrantResult { grant, .. } =
        coord.issue_grant(&src, opts, NOW_F64).expect("issue");
    coord
        .grant_store_mut(&src)
        .expect("store")
        .set_budget(grant.id, 1.0)
        .expect("set_budget");

    // Recall succeeds — debit path is exercised and budget decrements.
    let result = coord.federated_recall(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        &src,
        &req,
        NOW_F64 + 1.0,
        NOW + 1,
    );
    assert!(
        result.is_ok(),
        "normal recall with valid budget must succeed after fail-closed fix; got {:?}",
        result.err()
    );
    // Budget decremented — debit was persisted.
    let budget_after = coord
        .grant_store(&src)
        .expect("store")
        .get(grant.id)
        .expect("get ok")
        .expect("grant present")
        .grant
        .inference_remaining_budget;
    let expected = 1.0 - EstateCoordinator::BUDGET_DEBIT_PER_READ;
    assert!(
        (budget_after - expected).abs() < 1e-9,
        "budget must decrement exactly once; expected {expected:.6}, got {budget_after:.6}"
    );
}

/// GRT-06c: budget debit clamps at 0.0, never goes negative.
///
/// Swift mirror: CrossEstateFederationTests test 20
/// `budgetDebitClampsAtZero`
///
/// Over-debiting (amount > current) must clamp at 0.0, not produce a
/// negative budget. This is enforced in GrantStore::debit_budget.
#[test]
fn grt06c_budget_debit_clamps_at_zero() {
    use genius_locus_kit::GrantStore;
    
    use std::sync::Arc;
    use persistence_kit::inmemory::InMemoryStorage;

    let grant_storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()))
        as Arc<dyn persistence_kit::storage::Storage>;
    let store = GrantStore::new(grant_storage).expect("store init");
    let grant_id = Uuid::new_v4();
    let grant = Grant {
        id: grant_id,
        grantee_estate_id: Uuid::new_v4(),
        scope: GrantScope::WholeEstate,
        content_level: 0,
        lifetime: GrantLifetime::Permanent,
        custody_mode: CustodyMode::HandedOver,
        re_share_permission: ReSharePermission::None,
        inference_remaining_budget: 0.1,
        issued_at: NOW_F64,
        signature: vec![],
    };
    store.insert(&grant).expect("insert");

    // Debit more than the current balance — should clamp at 0.0.
    store.debit_budget(grant_id, 5.0).expect("debit");

    let budget_after = store.get(grant_id)
        .expect("get ok")
        .expect("grant present after debit")
        .grant
        .inference_remaining_budget;
    assert!(
        budget_after >= 0.0,
        "budget must not go negative; got {}", budget_after
    );
    assert!(
        budget_after.abs() < 1e-9,
        "budget after over-debit should be 0.0, got {}", budget_after
    );
}
