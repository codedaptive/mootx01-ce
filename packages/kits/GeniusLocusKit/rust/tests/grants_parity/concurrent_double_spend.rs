// codechi:test rit
// Past 150 lines: its two GRT-07 force-tests are 56 and 77 lines, moved whole.

use genius_locus_kit::{CustodyMode, EstateCoordinator, Grant, GrantLifetime, GrantOptions, GrantScope, IssueGrantResult, ReSharePermission};
use std::sync::Arc;
use uuid::Uuid;
use locus_kit::filter::RecallFrame;

use super::support::{NOW, NOW_F64};

// ---------------------------------------------------------------------------
// GRT-07 — Concurrency double-spend force-tests (P0 blocker)
//
// Verifies that concurrent federated reads cannot drive the inference budget
// below zero or double-grant the last quantum.
//
// Rust enforcement model:
//   The `EstateCoordinator` is `!Sync` and must be accessed from a single
//   thread or behind a `Mutex`. In the MCP server it lives in a `Mutex<_>`.
//   The `GrantStore` is backed by `InMemoryStorage`, whose `Mutex<State>`
//   serialises all row operations. These two locks together prevent
//   double-spending in the same way the Swift actor's single-threaded serial
//   queue does.
//
//   The force-test simulates the failure mode by spawning N threads, each
//   of which holds a clone of the `Arc<dyn Storage>` (not the
//   `EstateCoordinator`) and calls `debit_budget` concurrently. Because the
//   storage backend's internal mutex serialises all writes, only one thread
//   can win the race to debit the last quantum and the budget must never go
//   negative.
//
// Mirror of Swift CrossEstateFederationTests (concurrent budget tests).
// ---------------------------------------------------------------------------

/// GRT-07a: Sequential debits against the GrantStore never drive the budget
/// below zero.
///
/// This test verifies the clamp-at-zero invariant through the storage layer:
/// after N debits each larger than the remaining budget, the final persisted
/// budget must be exactly 0.0 — never negative.
///
/// Rust enforcement model:
///   The `EstateCoordinator` is `!Sync` and serialises all access behind a
///   `Mutex<EstateCoordinator>` in the MCP server. The coordinator's
///   `federated_recall` takes `&mut self` which prevents reentrancy from the
///   same thread. The test validates the storage-layer clamp; the
///   coordinator-level serial guarantee is tested in GRT-07b.
///
/// Swift mirror: CrossEstateFederationTests concurrent budget gate tests.
/// The Swift actor enforces the same invariant via its serial executor.
#[test]
fn grt07a_sequential_debits_never_go_negative() {
    use genius_locus_kit::GrantStore;
    use persistence_kit::inmemory::InMemoryStorage;
    use persistence_kit::storage::Storage;

    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()))
        as Arc<dyn Storage>;
    let store = GrantStore::new(Arc::clone(&storage)).expect("store init");

    // Seed a grant with exactly one quantum of budget.
    let grant_id = Uuid::new_v4();
    let grant = Grant {
        id: grant_id,
        grantee_estate_id: Uuid::new_v4(),
        scope: GrantScope::WholeEstate,
        content_level: 0,
        lifetime: GrantLifetime::Permanent,
        custody_mode: CustodyMode::HandedOver,
        re_share_permission: ReSharePermission::None,
        inference_remaining_budget: EstateCoordinator::BUDGET_DEBIT_PER_READ,
        issued_at: NOW_F64,
        signature: vec![],
    };
    store.insert(&grant).expect("insert");

    // Apply 8 sequential debits. Each sees the current budget and clamps.
    // Only the first debit reduces a positive budget; the rest hit 0.0.
    let n_debits = 8;
    let mut positive_count = 0usize;
    for _ in 0..n_debits {
        let pre = store.debit_budget(grant_id, EstateCoordinator::BUDGET_DEBIT_PER_READ)
            .expect("debit");
        if pre > 0.0 { positive_count += 1; }
    }

    // Post-condition: final budget must be >= 0.0 (clamped, not negative).
    let final_budget = store.get(grant_id)
        .expect("get ok")
        .expect("grant present")
        .grant
        .inference_remaining_budget;
    assert!(
        final_budget >= 0.0,
        "GRT-07a: debits must not produce negative budget; got {final_budget}"
    );
    assert!(
        final_budget.abs() < 1e-9,
        "GRT-07a: final budget must be 0.0, got {final_budget}"
    );

    // Post-condition: exactly one debit observed positive pre-budget.
    assert_eq!(
        positive_count, 1,
        "GRT-07a: exactly one debit should observe a positive pre-budget"
    );
}

/// GRT-07b: Concurrent federated reads through a `Mutex<EstateCoordinator>`
/// cannot double-grant the last budget quantum.
///
/// N threads each hold a `Arc<Mutex<EstateCoordinator>>` and call
/// `federated_recall` concurrently. Because every call acquires the mutex
/// before proceeding, the calls are serialised — only one can run at a time.
/// The budget gate inside `federated_recall` checks the budget, refuses if
/// exhausted, and debits atomically (read-then-write inside a storage
/// transaction). The Mutex ensures no two calls interleave.
///
/// Expected result: exactly one call succeeds (the one that sees budget > 0),
/// and all subsequent calls fail with `BudgetExhausted`.
///
/// Rust enforcement model:
///   `EstateCoordinator` is `!Sync`. The `Mutex<EstateCoordinator>` in
///   the MCP server is the equivalent of the Swift actor's serial queue.
///   This test mirrors that pattern directly.
///
/// Swift mirror: CrossEstateFederationTests concurrent budget gate tests.
#[test]
fn grt07b_concurrent_coordinator_recalls_do_not_double_grant_last_quantum() {
    use std::sync::{Arc, Mutex};

    // Build a two-estate coordinator behind a Mutex.
    let mut inner_coord = EstateCoordinator::new();
    let src_store: Arc<dyn locus_kit::drawer_store::DrawerStore> =
        Arc::new(locus_kit::drawer_store_inmemory::InMemoryDrawerStore::new(NOW, None).unwrap());
    let req_store: Arc<dyn locus_kit::drawer_store::DrawerStore> =
        Arc::new(locus_kit::drawer_store_inmemory::InMemoryDrawerStore::new(NOW, None).unwrap());
    let src = inner_coord.open_with_federation(src_store, locus_kit::estate_types::OwnerCredentials::new("source"), 0, 100, true).expect("open source");
    let req = inner_coord.open(req_store, locus_kit::estate_types::OwnerCredentials::new("requester"), 0, 100).expect("open req");
    let requester_uuid = Uuid::from_bytes(req.estate_uuid);

    // Issue a grant with exactly one quantum of budget.
    let opts = GrantOptions {
        grantee_estate_id: requester_uuid,
        scope: GrantScope::WholeEstate,
        custody_mode: CustodyMode::HandedOver,
        lifetime: GrantLifetime::Permanent,
        content_level: 0,
        re_share_permission: ReSharePermission::None,
    };
    let IssueGrantResult { grant, .. } =
        inner_coord.issue_grant(&src, opts, NOW_F64).expect("issue");
    // Set budget to exactly one quantum.
    inner_coord.grant_store_mut(&src).expect("store")
        .set_budget(grant.id, EstateCoordinator::BUDGET_DEBIT_PER_READ)
        .expect("set_budget");

    let coord = Arc::new(Mutex::new(inner_coord));

    // Spawn N threads, each competing for the single federated recall quota.
    let n_threads = 8;
    let results: Arc<Mutex<Vec<Result<(), ()>>>> = Arc::new(Mutex::new(Vec::new()));
    let mut handles = Vec::new();
    for _ in 0..n_threads {
        let coord_clone = Arc::clone(&coord);
        let results_clone = Arc::clone(&results);
        let src_c = src;
        let req_c = req;
        handles.push(std::thread::spawn(move || {
            let mut guard = coord_clone.lock().unwrap();
            let outcome = guard.federated_recall(
                RecallFrame::new(vec![]),
                &src_c,
                &req_c,
                NOW_F64 + 1.0,
                NOW + 1,
            );
            let r = if outcome.is_ok() { Ok(()) } else { Err(()) };
            results_clone.lock().unwrap().push(r);
        }));
    }
    for h in handles { h.join().expect("thread panicked"); }

    // Post-condition: exactly one call succeeded (budget was available).
    let results = results.lock().unwrap();
    let success_count = results.iter().filter(|r| r.is_ok()).count();
    assert_eq!(
        success_count, 1,
        "GRT-07b: exactly one recall should succeed when budget = one quantum; got {success_count}"
    );

    // Post-condition: the final stored budget is 0.0.
    let final_budget = coord.lock().unwrap()
        .grant_store_mut(&src)
        .expect("store")
        .get(grant.id)
        .expect("get ok")
        .expect("grant present")
        .grant
        .inference_remaining_budget;
    assert!(
        final_budget.abs() < 1e-9,
        "GRT-07b: final budget must be 0.0 after one successful recall; got {final_budget}"
    );
}
