// codechi:test rit
use super::*;
use super::pre_read_faults::open_one_with_faulting_storage;
use super::support::*;
use persistence_kit::{StorageError, StorageErrorClass};

#[test]
fn storage_fault_names_the_swift_verb() {
    let cases = [
        // Sources/GeniusLocusKit/Verbs/GeniusLocusKit+captureTunnel.swift:29
        ("captureTunnel", "drawers"),
        // Sources/GeniusLocusKit/Verbs/GeniusLocusKit+acceptDeclineKGFact.swift:33
        ("acceptKGFact", "kg_facts"),
        // Sources/GeniusLocusKit/Verbs/GeniusLocusKit+acceptDeclineKGFact.swift:50
        ("declineKGFact", "kg_facts"),
        // Sources/GeniusLocusKit/Verbs/GeniusLocusKit+markRecallUsed.swift:55
        ("markRecallUsed", "recall_trace"),
        // Sources/GeniusLocusKit/Verbs/GeniusLocusKit+countRecallTraces.swift:30
        ("countRecallTraces", "recall_trace"),
        // Sources/GeniusLocusKit/Verbs/GeniusLocusKit+reanchorAnchor.swift:31
        ("reanchorAnchor", "drawers"),
    ];
    let mut failures = Vec::new();
    for (label, table) in cases {
        let result = std::panic::catch_unwind(|| {
            let (coord, handle, cell) = open_one_with_faulting_storage(table);
            let id = match label {
                "acceptKGFact" | "declineKGFact" => {
                    let drawer = coord.capture(&handle, cap_frame("fact source"), NOW).unwrap();
                    coord.add_kg_fact(&handle, "subject", "predicate", "object", &drawer.id, NOW)
                        .unwrap().id
                }
                "captureTunnel" | "reanchorAnchor" => coord
                    .capture(&handle, cap_frame("fault source"), NOW).unwrap().id,
                _ => String::new(),
            };
            cell.arm(StorageError::TransactionConflict { detail: "verb fault".into() });
            let error = match label {
                "captureTunnel" => {
                    let mut frame = tunnel_frame("source", "target", "related");
                    frame.source_drawer_id = Some(id.clone());
                    coord.capture_tunnel(&handle, frame, NOW).map(|_| ())
                }
                "acceptKGFact" => coord.accept_kg_fact(&handle, &id, "reviewer", NOW),
                "declineKGFact" => coord.decline_kg_fact(&handle, &id, "reviewer", None, NOW),
                "markRecallUsed" => coord.mark_recall_used(
                    &handle, "target", "2023-01-01T00:00:00Z", "2024-01-01T00:00:00Z",
                ).map(|_| ()),
                "countRecallTraces" => coord.count_recall_traces(&handle).map(|_| ()),
                "reanchorAnchor" => coord.reanchor_anchor_at(
                    &handle, &id, LatticeAnchor::udc("1"), "reviewer", "repair", NOW,
                ),
                _ => unreachable!(),
            }.expect_err("the armed storage query must fail");
            match error {
                VerbDispatchError::Verb(VerbError::UnderlyingStorageFailure { verb, class, .. }) => {
                    assert_eq!(class, StorageErrorClass::TransactionConflict, "{label}");
                    assert_eq!(verb, label, "{label}");
                }
                other => panic!("{label}: expected storage failure, got {other:?}"),
            }
        });
        if result.is_err() {
            failures.push(label);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

macro_rules! worker_refusal_cases {
    ($( $name:ident: $method:ident $(, $arg:expr)* => $expected:literal; )*) => {
        $(
            #[test]
            fn $name() {
                let (mut coord, handle, _) = open_one_with_faulting_storage("matrix_state");
                coord.matrix_refresh_owner_for_test(&handle).unwrap().close();
                match coord.$method(&handle, NOW $(, $arg)*).map(|_| ()) {
                    Err(VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure { verb, reason })) => {
                        assert_eq!(verb, $expected);
                        assert_eq!(reason, "matrix refresh cancelled");
                    }
                    other => panic!("expected underlying estate failure, got {other:?}"),
                }
            }
        )*
    };
}

worker_refusal_cases! {
    request_matrix_refresh_maps_worker_refusals: request_matrix_refresh, crate::matrix::MatrixRefreshLimits::default(), false => "requestMatrixRefresh";
    run_training_tick_maps_worker_refusals: run_training_tick => "runTrainingTick";
    run_temporal_causality_fold_maps_worker_refusals: run_temporal_causality_fold => "runTemporalCausalityFold";
}

macro_rules! training_conflict_cases {
    ($( $name:ident: $method:ident => $expected:literal; )*) => {
        $(
            #[test]
            fn $name() {
                let (mut coord, handle, _) = open_one_with_faulting_storage("unused");
                let storage = coord.inventory_snapshot_storage(&handle).unwrap();
                storage.audit_log().append_batch((0..125).map(|i| persistence_kit::AuditEvent {
                    event_id: uuid::Uuid::new_v4(),
                    estate_uuid: uuid::Uuid::from_bytes(handle.estate_uuid),
                    row_id: uuid::Uuid::new_v4(),
                    hlc: substrate_types::hlc::HLC { physical_time: NOW + i, logical_count: 0, node_id: 1 },
                    verb: "capture".into(),
                    before_adjective: None,
                    before_operational: None,
                    before_provenance: None,
                    after_adjective: 0,
                    after_operational: 0,
                    after_provenance: 0,
                    before_lattice_anchor: None,
                    after_lattice_anchor: 0,
                    before_lattice_qid: None,
                    after_lattice_qid: 0,
                    actor: "capture".into(),
                    reason: None,
                }).collect()).unwrap();
                let owner = coord.matrix_refresh_owner_for_test(&handle).unwrap();
                let seams = owner.test_seams();
                seams.arm_park_next_pass();
                let (_, ticket) = coord.request_matrix_refresh(&handle, NOW, Default::default(), true).unwrap();
                let parked = seams.wait_parked(std::time::Duration::from_secs(5));
                let result = if parked { Some(coord.$method(&handle, NOW)) } else { None };
                seams.release_parked_pass();
                ticket.wait().unwrap();
                assert!(parked, "training pass must park");
                assert_eq!(result.unwrap(), Err(VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                    verb: $expected.into(),
                    reason: "matrix publication conflict".into(),
                })));
            }
        )*
    };
}

training_conflict_cases! {
    rebuild_derived_accelerators_maps_training_conflict: rebuild_derived_accelerators => "rebuildDerivedAccelerators";
    run_temporal_causality_fold_maps_training_conflict: run_temporal_causality_fold => "runTemporalCausalityFold";
}

#[test]
fn matrix_refresh_status_maps_corrupt_watermark() {
    use persistence_kit::TypedValue::{Int, Text, Timestamp};

    let (coord, handle, _) = open_one_with_faulting_storage("unused");
    let storage = coord.inventory_snapshot_storage(&handle).unwrap();
    crate::matrix::MatrixRecordStore::new(storage.clone()).prepare().unwrap();
    let estate = uuid::Uuid::from_bytes(handle.estate_uuid).to_string();
    storage.row_store().upsert("matrix_state", [
        ("estate_id".into(), Text(estate.clone())),
        ("active_generation".into(), Text("corrupt".into())),
        ("migration_phase".into(), Text("complete".into())),
        ("reclaimed_bytes".into(), Int(0)),
    ].into_iter().collect(), &["estate_id".into()]).unwrap();
    storage.row_store().upsert("matrix_generations", [
        ("estate_id".into(), Text(estate)),
        ("generation".into(), Text("corrupt".into())),
        ("phase".into(), Text("ready".into())),
        ("cell_count".into(), Int(0)),
        ("live_row_count".into(), Int(0)),
        ("last_physical_ms".into(), Int(0)),
        ("last_logical".into(), Int(i64::MAX)),
        ("last_node".into(), Int(0)),
        ("decayed_as_of_ms".into(), Int(0)),
        ("updated_at".into(), Timestamp(NOW)),
    ].into_iter().collect(), &["estate_id".into(), "generation".into()]).unwrap();
    match coord.matrix_refresh_status(&handle) {
        Err(VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure { verb, reason })) => {
            assert_eq!(verb, "matrixRefreshStatus");
            assert_eq!(reason, "corrupt matrix record: invalid matrix watermark");
        }
        other => panic!("expected corrupt matrix record failure, got {other:?}"),
    }
}

#[test]
fn rebuild_storage_failure_keeps_its_class() {
    let (mut coord, handle, cell) = open_one_with_faulting_storage("drawers");
    let fault = StorageError::TransactionConflict { detail: "verb fault".into() };
    cell.arm(fault.clone());
    match coord.rebuild_derived_accelerators(&handle, NOW) {
        Err(VerbDispatchError::Verb(VerbError::UnderlyingStorageFailure { verb, class, reason })) => {
            assert_eq!(verb, "rebuildDerivedAccelerators");
            assert_eq!(class, StorageErrorClass::TransactionConflict);
            assert_eq!(reason, fault.to_string());
        }
        other => panic!("expected storage failure, got {other:?}"),
    }
}

#[test]
fn fold_failure_names_the_fold_verb() {
    let (mut coord, handle, cell) = open_one_with_faulting_storage("nodes");
    let drawer = coord.capture(&handle, cap_frame("fold source"), NOW).unwrap();
    let storage: Arc<dyn persistence_kit::Storage> = Arc::new(
        persistence_kit::inmemory::InMemoryStorage::with_estate(uuid::Uuid::new_v4()),
    );
    let corpus = crate::test_support::attached_corpus(
        &coord, &handle, storage, vec![EmbeddingModelConfig::Deterministic],
    );
    coord.register_corpus(&handle, corpus).unwrap();
    cell.arm(StorageError::TransactionConflict { detail: "verb fault".into() });
    match coord.withdraw(&handle, &drawer.id, None, NOW) {
        Err(VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure { verb, .. })) => {
            assert_eq!(verb, "foldDerivedSourceMutation");
        }
        other => panic!("expected fold failure, got {other:?}"),
    }
}

#[test]
fn recall_and_matrix_storage_failures_keep_their_class() {
    let cases = [
        ("similarRecall", "drawers", StorageErrorClass::TransactionConflict),
        ("matrixRefreshStatus", "matrix_state", StorageErrorClass::TransactionConflict),
    ];
    let mut failures = Vec::new();
    for (label, table, expected_class) in cases {
        let result = std::panic::catch_unwind(|| {
            let (mut coord, handle, cell) = open_one_with_faulting_storage(table);
            let storage = coord.inventory_snapshot_storage(&handle).unwrap();
            let fault = StorageError::TransactionConflict { detail: "verb fault".into() };
            let expected_reason = match label {
                "similarRecall" => {
                    let corpus = crate::test_support::attached_corpus(
                        &coord, &handle, storage, vec![EmbeddingModelConfig::Deterministic],
                    );
                    coord.register_corpus(&handle, corpus.clone()).unwrap();
                    let drawer = coord.capture(&handle, cap_frame("Project Falcon rollout checklist owner Maria"), NOW).unwrap();
                    assert!(corpus.index_content(&drawer.id, NOW).unwrap());
                    assert!(!coord.similar_recall(&handle, "Project Falcon rollout checklist owner Maria", 10,
                        Filter::SensitivityAtMost(locus_kit::adjectives::AdjectiveSensitivity::Secret), NOW).unwrap().is_empty());
                    cell.arm(fault.clone());
                    fault.to_string()
                }
                "matrixRefreshStatus" => {
                    crate::matrix::MatrixRecordStore::new(storage).prepare().unwrap();
                    cell.arm(fault.clone());
                    fault.to_string()
                }
                _ => unreachable!(),
            };
            let error = match label {
                "similarRecall" => coord.similar_recall(&handle, "Project Falcon rollout checklist owner Maria", 10,
                    Filter::SensitivityAtMost(locus_kit::adjectives::AdjectiveSensitivity::Secret), NOW).map(|_| ()),
                "matrixRefreshStatus" => coord.matrix_refresh_status(&handle).map(|_| ()),
                _ => unreachable!(),
            }.expect_err("the storage failure must propagate");
            match error {
                VerbDispatchError::Verb(VerbError::UnderlyingStorageFailure { verb, class, reason }) => {
                    assert_eq!(verb, label, "{label}");
                    assert_eq!(class, expected_class, "{label}");
                    assert_eq!(reason, expected_reason, "{label}");
                }
                other => panic!("{label}: expected storage failure, got {other:?}"),
            }
        });
        if result.is_err() {
            failures.push(label);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
