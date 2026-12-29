// codechi:test rit
//! The session at close (an operation outstanding when the body returns rolls
//! back, one that ended before commits), and how body and boundary errors come
//! back to the caller.

use super::*;

/// Rust twin of `operationOutstandingAtCloseRollsBack`. No Rust operation can be in flight
/// when the body returns: other threads are refused at entry and the body thread is
/// sequential. The twin takes the only Rust route to the same outcome: the body spawns and
/// joins a thread whose participant is refused, which poisons the session, so the boundary
/// fails with InvalidPayload and commits nothing.
#[test]
fn operation_outstanding_at_close_rolls_back() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        let mut refused = None;
        let outcome = boundary(&rig.store, |rows| {
            rig.store.begin_shadow_generation_into(&[MODEL], rows)?;
            refused = Some(std::thread::scope(|scope| {
                scope
                    .spawn(|| rig.store.add_payloads_into(&inputs(MODEL, "late", 100, 1), rows))
                    .join()
                    .expect("thread")
            }));
            Ok(())
        });
        assert_invalid_payload(&refused.expect("the thread ran"), &rig.case("thread participant"));
        assert_refused_rollback(outcome, &rig.case("boundary"));
        assert_eq!(rig.registry(MODEL), None, "{}", rig.case("registry"));
        assert_eq!(rig.rows("vectors"), Vec::<Row>::new(), "{}", rig.case("vectors"));
    }
}

/// Operations that end before the body returns leave no marker set at close: the boundary
/// commits all of them.
#[test]
fn operation_exit_before_close_commits() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        let outcome = boundary(&rig.store, |rows| {
            let begun = rig.store.begin_shadow_generation_into(&[MODEL], rows)?;
            rig.store.add_payloads_into(&inputs(MODEL, "session", 110, 1), rows)?;
            advance_token(rows, 1).map_err(store_unavailable)?;
            Ok(begun[MODEL])
        });
        assert_eq!(outcome, Ok(1), "{}", rig.case("boundary commits"));
        assert_eq!(
            rig.registry(MODEL),
            Some(Reg { serving: 0, shadow: Some(1), state: Some("building".to_string()) }),
            "{}",
            rig.case("registry")
        );
        assert_eq!(rig.generation_of(MODEL, "session-0"), Some(1), "{}", rig.case("payload"));
        assert_eq!(rig.token(), Some(1), "{}", rig.case("token"));
    }
}

/// Rust twin of `operationExitAfterCloseSnapshotRollsBack`, by the documented equivalent
/// route. Rust has no close seam and no operation can exit after the close snapshot, so the
/// twin refuses an operation from another thread while the body thread is inside a direct
/// forward (the marker set): the session is poisoned, the forward completes, and the
/// boundary rolls back without hanging.
#[test]
fn operation_exit_after_close_snapshot_rolls_back() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        let refused: Slot<Result<(), SynapseKitError>> = Slot::default();
        let outcome = boundary(&rig.store, |rows| {
            let (store, hook_rows, hook_slot) = (rig.store.clone(), rows.clone(), refused.clone());
            rig.tap.arm(UPSERTS, CALLER_TABLE, Moment::Before, Box::new(move || {
                let result = std::thread::scope(|scope| {
                    scope
                        .spawn(|| store.begin_shadow_generation_into(&[MODEL], &hook_rows).map(drop))
                        .join()
                        .expect("thread")
                });
                put(&hook_slot, result);
                Ok(())
            }));
            advance_token(rows, 1).map_err(store_unavailable)
        });
        assert_invalid_payload(&taken(&refused).expect("the hook ran"), &rig.case("thread participant"));
        assert_refused_rollback(outcome, &rig.case("boundary"));
        assert_eq!(rig.token(), None, "{}", rig.case("token"));
        assert_eq!(rig.registry(MODEL), None, "{}", rig.case("registry"));
    }
}

/// A body that fails with a StorageError gets that exact value back, and nothing commits.
#[test]
fn body_storage_error_propagates_unchanged() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        let injected = StorageError::ConstraintViolation { detail: "caller token is stale".to_string() };
        let outcome: Result<(), StorageError> = rig.store.with_shadow_mutation_transaction(
            |rows: &Arc<dyn RowStore>| -> Result<(), StorageError> {
                rig.store
                    .begin_shadow_generation_into(&[MODEL], rows)
                    .map_err(|e| StorageError::BackendError { underlying: format!("{e:?}") })?;
                advance_token(rows, 1)?;
                Err(injected.clone())
            },
            |e: SynapseKitError| StorageError::BackendError { underlying: format!("{e:?}") },
        );
        assert_eq!(outcome, Err(injected), "{}", rig.case("the body's error, unchanged"));
        assert_eq!(rig.registry(MODEL), None, "{}", rig.case("registry"));
        assert_eq!(rig.token(), None, "{}", rig.case("token"));
    }
}

/// A body's own typed error comes back unchanged; errors the boundary raises (a refused
/// session, a failed commit) come back through `owner_error`.
#[test]
fn body_typed_error_propagates_unchanged() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        let stale: Result<(), StaleGuard> = guarded(&rig.store, |rows| {
            rig.store.begin_shadow_generation_into(&[MODEL], rows).map_err(StaleGuard::Owner)?;
            Err(StaleGuard::Stale { expected: 1, found: 2 })
        });
        assert_eq!(stale, Err(StaleGuard::Stale { expected: 1, found: 2 }), "{}", rig.case("body error"));
        assert_eq!(rig.registry(MODEL), None, "{}", rig.case("registry"));

        let refused: Result<(), StaleGuard> = guarded(&rig.store, |rows| {
            let _ = rows.delete("vectors", &StoragePredicate::IsTrue);
            Ok(())
        });
        assert_eq!(
            refused,
            Err(StaleGuard::Owner(SynapseKitError::InvalidPayload(REFUSED_ROLLBACK.to_string()))),
            "{}",
            rig.case("refusal through owner_error")
        );

        let fault = StorageError::BackendError { underlying: "injected commit failure".to_string() };
        let commit_fault = fault.clone();
        rig.tap.arm_before_commit(Box::new(move || Err(commit_fault)));
        let failed: Result<(), StaleGuard> =
            guarded(&rig.store, |rows| rig.store.begin_shadow_generation_into(&[MODEL], rows).map(drop).map_err(StaleGuard::Owner));
        assert_eq!(
            failed,
            Err(StaleGuard::Owner(SynapseKitError::StoreUnavailable(fault.to_string()))),
            "{}",
            rig.case("commit failure through owner_error")
        );
        assert_eq!(rig.registry(MODEL), None, "{}", rig.case("registry after the failed commit"));
    }
}
