// codechi:test rit
//! Session operations refused for where they run: re-entered from a hook inside
//! another session operation, called from another thread, or made on rows that
//! escaped the body. Each refusal comes before I/O and poisons the session.

use super::*;

/// A payload participant re-entered from a hook inside begin's registry upsert, on the
/// same session, is refused with InvalidPayload and writes nothing. The refusal poisons
/// the session, so the boundary rolls back: no registry row, no payload row, peak 0.
#[test]
fn reentrant_payload_in_begin_upsert_window_is_refused() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        let reentry: Slot<Result<(), SynapseKitError>> = Slot::default();
        let outcome = boundary(&rig.store, |rows| {
            let (store, hook_rows, hook_slot) = (rig.store.clone(), rows.clone(), reentry.clone());
            rig.tap.arm(UPSERTS, "vector_generations", Moment::After, Box::new(move || {
                put(&hook_slot, store.add_payloads_into(&inputs(MODEL, "reentrant", 1, 1), &hook_rows));
                Ok(())
            }));
            rig.store.begin_shadow_generation_into(&[MODEL], rows).map(drop)
        });
        assert_invalid_payload(&taken(&reentry).expect("the hook ran"), &rig.case("re-entrant payload"));
        assert_refused_rollback(outcome, &rig.case("boundary"));
        assert_eq!(rig.tap.writes_to("vectors"), 0, "{}", rig.case("the refused payload writes no row"));
        assert_eq!(rig.registry(MODEL), None, "{}", rig.case("begin rolled back"));
        assert_eq!(rig.store.peak_shadow_storage_bytes(MODEL), 0, "{}", rig.case("peak"));
    }
}

/// A second begin re-entered from a hook inside begin's registry read is refused.
#[test]
fn reentrant_begin_in_registry_query_is_refused() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        let reentry: Slot<Result<(), SynapseKitError>> = Slot::default();
        let outcome = boundary(&rig.store, |rows| {
            let (store, hook_rows, hook_slot) = (rig.store.clone(), rows.clone(), reentry.clone());
            rig.tap.arm(READS, "vector_generations", Moment::After, Box::new(move || {
                put(&hook_slot, store.begin_shadow_generation_into(&[OTHER_MODEL], &hook_rows).map(drop));
                Ok(())
            }));
            rig.store.begin_shadow_generation_into(&[MODEL], rows).map(drop)
        });
        assert_invalid_payload(&taken(&reentry).expect("the hook ran"), &rig.case("re-entrant begin"));
        assert_refused_rollback(outcome, &rig.case("boundary"));
        assert_eq!(rig.registry(MODEL), None, "{}", rig.case("outer begin rolled back"));
        assert_eq!(rig.registry(OTHER_MODEL), None, "{}", rig.case("re-entrant begin wrote nothing"));
    }
}

/// A participant and a forward called from another thread are refused before any I/O:
/// InvalidPayload from the participant, TransactionConflict from the forward.
#[test]
fn participant_from_foreign_context_is_refused() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        let mut seen = None;
        let outcome = boundary(&rig.store, |rows| {
            seen = Some(std::thread::scope(|scope| {
                scope
                    .spawn(|| {
                        let begin = rig.store.begin_shadow_generation_into(&[MODEL], rows).map(drop);
                        let forward = rows.query(CALLER_TABLE, None, &[], None, None).map(drop);
                        (me(), begin, forward)
                    })
                    .join()
                    .expect("foreign thread")
            }));
            Ok(())
        });
        let (thread, begin, forward) = seen.expect("the body ran");
        assert_invalid_payload(&begin, &rig.case("participant from another thread"));
        assert!(
            matches!(forward, Err(StorageError::TransactionConflict { .. })),
            "{}: forward from another thread: {forward:?}",
            rig.case("")
        );
        assert_eq!(rig.tap.io_on(thread), 0, "{}", rig.case("the foreign thread reached no row"));
        assert_refused_rollback(outcome, &rig.case("boundary"));
        assert_eq!(rig.registry(MODEL), None, "{}", rig.case("nothing committed"));
    }
}

/// Rows that escape the body are refused after the boundary returns: forwards with
/// TransactionEnded, participants with InvalidPayload, all before I/O. The boundary that
/// let them escape committed, and the next one is not busy.
#[test]
fn escaped_rows_after_body_are_refused() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        let escaped: Arc<dyn RowStore> =
            boundary(&rig.store, |rows| Ok(rows.clone())).expect("an empty boundary commits");
        let before = rig.tap.io_on(me());
        for (name, result) in every_forward(&escaped) {
            assert!(
                matches!(result, Err(StorageError::TransactionEnded { .. })),
                "{}: escaped {name}: {result:?}",
                rig.case("")
            );
        }
        for (name, result) in every_participant(&rig, &escaped, false) {
            assert_invalid_payload(&result, &rig.case(&format!("escaped {name}")));
        }
        assert_eq!(rig.tap.io_on(me()), before, "{}", rig.case("escaped calls reach no row"));
        assert_eq!(rig.registry(MODEL), None, "{}", rig.case("registry"));
        assert_eq!(rig.token(), None, "{}", rig.case("token"));
        boundary(&rig.store, |_| Ok(())).expect("the next boundary is not busy");
    }
}
