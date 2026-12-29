// codechi:test rit
//! Refusals on the session rows: a swallowed refusal still rolls back, forwards
//! refuse with PersistenceKit errors, a closed session refuses empty participants,
//! and direct writes to SynapseKit tables are refused.

use super::*;
use persistence_kit::{Column, GroupKey, RowGroupCount};

/// A body that swallows a refusal and returns Ok still rolls back: the boundary fails with
/// InvalidPayload, and none of the body's accepted work is committed or cached.
#[test]
fn refused_operation_rolls_back_the_boundary() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        let outcome = boundary(&rig.store, |rows| {
            rig.store.begin_shadow_generation_into(&[MODEL], rows)?;
            rig.store.add_payloads_into(&inputs(MODEL, "session", 80, 2), rows)?;
            advance_token(rows, 1).map_err(store_unavailable)?;
            let swallowed = rows.insert("vectors", token_values("direct", 1));
            assert!(swallowed.is_err(), "the direct write is refused");
            Ok(())
        });
        assert_refused_rollback(outcome, &rig.case("boundary"));
        assert_eq!(rig.registry(MODEL), None, "{}", rig.case("registry"));
        assert_eq!(rig.rows("vectors"), Vec::<Row>::new(), "{}", rig.case("vectors"));
        assert_eq!(rig.token(), None, "{}", rig.case("token"));
        assert_eq!(rig.store.peak_shadow_storage_bytes(MODEL), 0, "{}", rig.case("peak"));
        assert!(rig.store.building_shadow_generations().expect("building").is_empty(), "{}", rig.case("building"));
        rig.add(&inputs(MODEL, "after", 81, 1));
        assert_eq!(rig.generation_of(MODEL, "after-0"), Some(0), "{}", rig.case("no shadow was cached"));
    }
}

#[test]
fn forwards_count_grouped_to_the_wrapped_store() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        let outcome = boundary(&rig.store, |rows| {
            advance_token(rows, 1).map_err(store_unavailable)?;
            for (name, value) in [("CORPUS", 1), ("alpha", 1), ("ignored", 2), ("Corpus", 2)] {
                rows.insert(CALLER_TABLE, token_values(name, value)).map_err(store_unavailable)?;
            }
            let value_one = StoragePredicate::Eq(Column::new(CALLER_TABLE, "value"), TypedValue::Int(1));
            rows.count_grouped(CALLER_TABLE, &GroupKey::AsciiLowercased("name".to_string()), Some(&value_one))
                .map_err(store_unavailable)
        });
        assert_eq!(
            outcome,
            Ok(vec![
                RowGroupCount { key: Some("alpha".to_string()), count: 1 },
                RowGroupCount { key: Some("corpus".to_string()), count: 1 },
                RowGroupCount { key: Some("reindex".to_string()), count: 1 },
            ]),
            "{}",
            rig.case("grouped caller rows")
        );
        assert!(
            rig.tap.log.lock().expect("log lock").iter().any(|io| io.op == Op::CountGrouped && io.table == CALLER_TABLE),
            "{}",
            rig.case("grouped count reached the wrapped store")
        );
    }
}

#[test]
fn forward_refusal_is_storage_error() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        let mut foreign = Vec::new();
        let outcome = boundary(&rig.store, |rows| {
            foreign = std::thread::scope(|scope| scope.spawn(|| every_forward(rows)).join().expect("foreign thread"));
            Ok(rows.clone())
        });
        for (name, result) in foreign {
            assert!(
                matches!(result, Err(StorageError::TransactionConflict { .. })),
                "{}: foreign {name}: {result:?}",
                rig.case("")
            );
        }
        assert_refused_rollback(outcome, &rig.case("foreign forwards poisoned the session"));
        let escaped = boundary(&rig.store, |rows| Ok(rows.clone())).expect("an empty boundary commits");
        for (name, result) in every_forward(&escaped) {
            assert!(
                matches!(result, Err(StorageError::TransactionEnded { .. })),
                "{}: closed {name}: {result:?}",
                rig.case("")
            );
        }
    }
}

/// On a closed session every participant refuses before its empty-input shortcut, with no
/// I/O. The ordinary route keeps its empty shortcut.
#[test]
fn closed_session_empty_participant_is_refused() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        let escaped = boundary(&rig.store, |rows| Ok(rows.clone())).expect("an empty boundary commits");
        let before = rig.tap.io_on(me());
        for (name, result) in every_participant(&rig, &escaped, true) {
            assert_invalid_payload(&result, &rig.case(&format!("closed empty {name}")));
        }
        assert_eq!(rig.tap.io_on(me()), before, "{}", rig.case("closed participants reach no row"));
        assert_eq!(
            rig.store.add_payloads_into(&[], &rig.storage.row_store()),
            Ok(()),
            "{}",
            rig.case("ordinary empty batch")
        );
    }
}

/// Every write form on the session rows against a SynapseKit table, in lower, upper and
/// mixed case, is refused with TransactionConflict "write to SynapseKit table <t> outside a
/// participant" before I/O, and the session rolls back. A read of `vectors` and a write to
/// the caller's table pass. The `<t>` in the detail is matched ignoring ASCII case: the
/// contract does not fix whether it echoes the caller's spelling.
#[test]
fn direct_write_to_synapse_table_is_refused() {
    const PREFIX: &str = "write to SynapseKit table ";
    const SUFFIX: &str = " outside a participant";
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        let durable = rig.durable();
        for table in OWNED_TABLES {
            for spelled in [table.to_string(), table.to_ascii_uppercase(), mixed_case(table)] {
                let mut refusals = Vec::new();
                let mut io = 0;
                let outcome = boundary(&rig.store, |rows| {
                    let before = rig.tap.len();
                    refusals = write_forms(rows, &spelled);
                    io = rig.tap.len() - before;
                    Ok(())
                });
                assert_eq!(io, 0, "{}", rig.case(&format!("{spelled}: no I/O")));
                for (form, result) in refusals {
                    let case = rig.case(&format!("{form} on {spelled}"));
                    match result {
                        Err(StorageError::TransactionConflict { detail }) => {
                            let named = detail
                                .strip_prefix(PREFIX)
                                .and_then(|rest| rest.strip_suffix(SUFFIX))
                                .unwrap_or_else(|| panic!("{case}: detail {detail:?}"));
                            assert!(named.eq_ignore_ascii_case(table), "{case}: detail names {named:?}");
                        }
                        other => panic!("{case}: expected TransactionConflict, got {other:?}"),
                    }
                }
                assert_refused_rollback(outcome, &rig.case(&spelled));
            }
        }
        assert_eq!(rig.durable(), durable, "{}", rig.case("nothing was written"));
        let read = boundary(&rig.store, |rows| {
            let read = rows.query("vectors", None, &[], None, None).map_err(store_unavailable)?;
            advance_token(rows, 3).map_err(store_unavailable)?;
            Ok(read.len())
        });
        assert_eq!(read, Ok(0), "{}", rig.case("a read of vectors passes"));
        assert_eq!(rig.token(), Some(3), "{}", rig.case("a write to the caller table commits"));
    }
}
