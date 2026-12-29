// codechi:test rit
//! Every participant commits or rolls back with the caller's own writes: a failed
//! token advance or a stale caller guard discards its writes and memory effects.

use super::*;

/// Every participant's transition and the caller's token commit together; a fault injected
/// on the token advance rolls both back, durable and in memory.
#[test]
fn token_atomicity_per_participant() {
    for backend in BACKENDS {
        for participant in PARTICIPANTS {
            let rig = Rig::new(backend);
            let building = participant.prepare(&rig);
            let synapse_before = rig.durable()[..4].to_vec();
            let committed = boundary(&rig.store, |rows| {
                participant.run(&rig, rows, building)?;
                advance_token(rows, 1).map_err(store_unavailable)
            });
            let case = rig.case(&format!("{participant:?} committed"));
            assert_eq!(committed, Ok(()), "{case}");
            assert_eq!(rig.token(), Some(1), "{case}: token");
            assert_ne!(rig.durable()[..4].to_vec(), synapse_before, "{case}: the transition is durable");

            let rig = Rig::new(backend);
            let building = participant.prepare(&rig);
            let (durable, memory) = (rig.durable(), rig.memory());
            let fault = StorageError::BackendError { underlying: "injected token fault".to_string() };
            let token_fault = fault.clone();
            rig.tap.arm(UPSERTS, CALLER_TABLE, Moment::Before, Box::new(move || Err(token_fault)));
            let rolled_back = boundary(&rig.store, |rows| {
                participant.run(&rig, rows, building)?;
                advance_token(rows, 1).map_err(store_unavailable)
            });
            let case = rig.case(&format!("{participant:?} rolled back"));
            assert_eq!(rolled_back, Err(store_unavailable(fault)), "{case}");
            assert_eq!(rig.durable(), durable, "{case}: durable state");
            assert_eq!(rig.memory(), memory, "{case}: store state");
        }
    }
}

/// A caller guard that finds its token stale after a participant ran returns its own error;
/// the participant's writes and every memory effect are discarded.
#[test]
fn stale_guard_writes_nothing_per_participant() {
    for backend in BACKENDS {
        for participant in PARTICIPANTS {
            let rig = Rig::new(backend);
            let building = participant.prepare(&rig);
            rig.inner
                .row_store()
                .upsert(CALLER_TABLE, token_values(TOKEN, 5), &token_key())
                .expect("caller token");
            let (durable, memory) = (rig.durable(), rig.memory());
            let outcome: Result<(), StaleGuard> = guarded(&rig.store, |rows| {
                participant.run(&rig, rows, building).map_err(StaleGuard::Owner)?;
                let found = rows
                    .query(CALLER_TABLE, None, &[], None, None)
                    .map_err(|e| StaleGuard::Owner(store_unavailable(e)))?
                    .iter()
                    .find_map(|row| match row.get("value") {
                        Some(TypedValue::Int(value)) => Some(*value),
                        _ => None,
                    })
                    .unwrap_or(0);
                Err(StaleGuard::Stale { expected: 4, found })
            });
            let case = rig.case(&format!("{participant:?}"));
            assert_eq!(outcome, Err(StaleGuard::Stale { expected: 4, found: 5 }), "{case}");
            assert_eq!(rig.durable(), durable, "{case}: durable state");
            assert_eq!(rig.memory(), memory, "{case}: store state");
        }
    }
}
