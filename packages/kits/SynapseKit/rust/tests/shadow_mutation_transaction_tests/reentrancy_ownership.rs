// codechi:test rit
//! Session operations refused for overlapping one another: re-entered from a direct
//! forward or overlapping a participant's own row I/O; and the inherited context
//! follows transaction ownership. Each refusal comes before I/O and poisons the
//! session.

use super::*;

/// A participant re-entered from a hook inside a direct forward is refused.
#[test]
fn reentrant_participant_from_direct_forward_is_refused() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        let reentry: Slot<Result<(), SynapseKitError>> = Slot::default();
        let mut forward = None;
        let outcome = boundary(&rig.store, |rows| {
            let (store, hook_rows, hook_slot) = (rig.store.clone(), rows.clone(), reentry.clone());
            rig.tap.arm(UPSERTS, CALLER_TABLE, Moment::After, Box::new(move || {
                put(&hook_slot, store.begin_shadow_generation_into(&[MODEL], &hook_rows).map(drop));
                Ok(())
            }));
            forward = Some(advance_token(rows, 1));
            Ok(())
        });
        assert_eq!(forward, Some(Ok(())), "{}", rig.case("the direct forward itself runs"));
        assert_invalid_payload(&taken(&reentry).expect("the hook ran"), &rig.case("re-entrant participant"));
        assert_refused_rollback(outcome, &rig.case("boundary"));
        assert_eq!(rig.token(), None, "{}", rig.case("token rolled back"));
        assert_eq!(rig.registry(MODEL), None, "{}", rig.case("registry"));
    }
}

/// A forward re-entered from a hook inside a direct forward is refused with
/// TransactionConflict, read or write.
#[test]
fn reentrant_forward_from_direct_forward_is_refused() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        let reentry: Slot<Vec<(&'static str, StorageResult<()>)>> = Slot::default();
        let outcome = boundary(&rig.store, |rows| {
            let (hook_rows, hook_slot) = (rows.clone(), reentry.clone());
            rig.tap.arm(UPSERTS, CALLER_TABLE, Moment::After, Box::new(move || {
                put(&hook_slot, vec![
                    ("query", hook_rows.query(CALLER_TABLE, None, &[], None, None).map(drop)),
                    ("insert", hook_rows.insert(CALLER_TABLE, token_values("nested", 9)).map(drop)),
                ]);
                Ok(())
            }));
            advance_token(rows, 1).map_err(store_unavailable)
        });
        for (name, result) in taken(&reentry).expect("the hook ran") {
            assert!(
                matches!(result, Err(StorageError::TransactionConflict { .. })),
                "{}: re-entrant {name}: {result:?}",
                rig.case("")
            );
        }
        assert_refused_rollback(outcome, &rig.case("boundary"));
        assert_eq!(rig.rows(CALLER_TABLE), Vec::<Row>::new(), "{}", rig.case("caller table rolled back"));
    }
}

/// A forward that overlaps a participant's own row I/O (the one way one Rust thread can
/// overlap two session operations) is refused with TransactionConflict.
#[test]
fn overlapping_session_operation_is_refused() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        let overlap: Slot<Vec<StorageResult<()>>> = Slot::default();
        let outcome = boundary(&rig.store, |rows| {
            let (hook_rows, hook_slot) = (rows.clone(), overlap.clone());
            rig.tap.arm(UPSERTS, "vector_generations", Moment::After, Box::new(move || {
                put(&hook_slot, vec![
                    hook_rows.query(CALLER_TABLE, None, &[], None, None).map(drop),
                    advance_token(&hook_rows, 1),
                ]);
                Ok(())
            }));
            rig.store.begin_shadow_generation_into(&[MODEL], rows).map(drop)
        });
        for result in taken(&overlap).expect("the hook ran") {
            assert!(
                matches!(result, Err(StorageError::TransactionConflict { .. })),
                "{}: overlapping forward: {result:?}",
                rig.case("")
            );
        }
        assert_eq!(rig.tap.writes_to(CALLER_TABLE), 0, "{}", rig.case("the refused write reached no row"));
        assert_refused_rollback(outcome, &rig.case("boundary"));
        assert_eq!(rig.registry(MODEL), None, "{}", rig.case("registry"));
    }
}

/// Rust's ownership unit is the body thread (PersistenceKit's tx_coordinator). A scoped
/// thread that runs session operations while none is in flight is refused, a participant
/// with InvalidPayload and a forward with TransactionConflict, before I/O. The Swift twin
/// accepts an inherited child task; the INTERFACE states this documented difference. The
/// body thread's own later participant is accepted, and the refusal still rolls back.
#[test]
fn inherited_context_follows_transaction_ownership() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        let mut seen = None;
        let outcome = boundary(&rig.store, |rows| {
            let child = std::thread::scope(|scope| {
                scope
                    .spawn(|| {
                        let payload = rig.store.add_payloads_into(&inputs(MODEL, "child", 70, 1), rows);
                        let forward = advance_token(rows, 1);
                        (me(), payload, forward)
                    })
                    .join()
                    .expect("child thread")
            });
            let own = rig.store.add_payloads_into(&inputs(MODEL, "body", 71, 1), rows);
            seen = Some((child, own));
            Ok(())
        });
        let ((thread, payload, forward), own) = seen.expect("the body ran");
        assert_invalid_payload(&payload, &rig.case("child participant"));
        assert!(
            matches!(forward, Err(StorageError::TransactionConflict { .. })),
            "{}: child forward: {forward:?}",
            rig.case("")
        );
        assert_eq!(rig.tap.io_on(thread), 0, "{}", rig.case("the child thread reached no row"));
        assert_eq!(own, Ok(()), "{}", rig.case("the body thread's participant is accepted"));
        assert_refused_rollback(outcome, &rig.case("boundary"));
        assert_eq!(rig.items_at(MODEL, 0), Vec::<String>::new(), "{}", rig.case("nothing committed"));
    }
}
