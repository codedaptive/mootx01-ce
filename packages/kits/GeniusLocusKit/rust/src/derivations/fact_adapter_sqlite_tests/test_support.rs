//! Shared estate, query and checkpoint helpers for the SQLite fact contract tests.

use super::*;

pub(super) fn peer(path:&std::path::Path)->(EstateCoordinator,EstateHandle,Arc<SqliteDrawerStore>,Arc<dyn Storage>) {
    let store=Arc::new(SqliteDrawerStore::from_path(path.to_str().unwrap(),NOW,None,5.0).unwrap());
    store.set_meta("estate_uuid","7815d24e-cdd1-43e0-8206-193747fa2949").unwrap();
    drop(store);
    let store=Arc::new(SqliteDrawerStore::from_path(path.to_str().unwrap(),NOW,None,5.0).unwrap());
    let storage=store.storage().unwrap();let mut coord=EstateCoordinator::new();
    let handle=coord.open(store.clone() as Arc<dyn DrawerStore>,OwnerCredentials::new("sqlite-fact-contract"),0,100).unwrap();
    crate::hydration::open_estate_layout(storage.as_ref()).unwrap();
    coord.permit_fact_extraction_for_testing(&handle,NOW).unwrap();
    (coord,handle,store,storage)
}
pub(super) const NOW:i64=1_790_000_000_000;
pub(super) const TEXT:&str="Ada's birthday is June 20. Ada lives in Paris.";
pub(super) fn query(source:&str)->FactQuery {
    FactQuery {catalog_id:FactShapeCatalog::CATALOG_ID.into(),shape_id:None,predicate_ids:vec!["birthday_on".into(),"lives_in".into()],
        subject:None,text_query:None,max_fact_sensitivity:None,exportable_facts_only:false,object:None,predicate:None,template_mask:None,review_state:None, event_after: None, event_before: None,
        scope:FactSourceScope::SourceIDs(vec![source.into()]),source_states:BTreeSet::from([FactSourceState::Current,FactSourceState::Superseded]),
        assertion_kinds:BTreeSet::from(["asserted".into()]),polarities:BTreeSet::from(["positive".into()]),modalities:BTreeSet::from(["factual".into()]),limit:10,cursor:None}
}

/// The reason, refusal count and next attempt in a source's fact checkpoint.
pub(super) fn checkpoint(coordinator: &std::sync::Mutex<EstateCoordinator>, handle: &EstateHandle, source_id: &str) -> serde_json::Value {
    coordinator.lock().unwrap().fact_checkpoints(handle).unwrap()
        .payloads(&crate::brain::fact_extraction_workflow::stream()).unwrap().iter()
        .map(|payload| serde_json::from_slice::<serde_json::Value>(payload).unwrap())
        .find(|state| state["sourceId"] == source_id).expect("the source's checkpoint")
}

/// Test seam: sets the partial-pass count in a source's fact checkpoint, so a
/// test can see whether a reset carries the bound over.
pub(super) fn seed_partial_passes(coordinator: &EstateCoordinator, handle: &EstateHandle, source_id: &str, passes: u64) {
    seed_checkpoint(coordinator,handle,source_id,|state| state["partialPasses"]=passes.into());
}

/// Test seam: rewrites a source's fact checkpoint in place.
pub(super) fn seed_checkpoint(coordinator: &EstateCoordinator, handle: &EstateHandle, source_id: &str, change: impl FnOnce(&mut serde_json::Value)) {
    let checkpoints=coordinator.fact_checkpoints(handle).unwrap();
    let stream=crate::brain::fact_extraction_workflow::stream();
    let payload=checkpoints.payloads(&stream).unwrap().into_iter()
        .find(|payload| serde_json::from_slice::<serde_json::Value>(payload).unwrap()["sourceId"]==source_id).expect("the source's checkpoint");
    let mut state:serde_json::Value=serde_json::from_slice(&payload).unwrap();
    change(&mut state);
    assert!(checkpoints.compare_and_swap(&crate::brain::fact_extraction_workflow::work_id(source_id),&stream,Some(&payload),
        &serde_json::to_vec(&state).unwrap(),queuekit::HLC {physical_time:0,logical_count:0,node_id:0}).unwrap());
}

/// A source's fact checkpoint, read straight from the coordinator.
pub(super) fn checkpoint_of(coordinator: &EstateCoordinator, handle: &EstateHandle, source_id: &str) -> serde_json::Value {
    coordinator.fact_checkpoints(handle).unwrap().payloads(&crate::brain::fact_extraction_workflow::stream()).unwrap().iter()
        .map(|payload| serde_json::from_slice::<serde_json::Value>(payload).unwrap())
        .find(|state| state["sourceId"] == source_id).expect("the source's checkpoint")
}

/// Staged fact-extraction publication results for `source_id` that no
/// acceptance pointer names: what a declined or refused publication would
/// leave behind. The duty's attempt records (no artifact, coverage not
/// complete) are not publications and are never discarded.
pub(super) fn unaccepted_fact_results(storage: &Arc<dyn Storage>, source_id: &str) -> usize {
    let accepted:BTreeSet<String>=storage.row_store().query("derivation_acceptance",None,&[],None,None).unwrap().into_iter()
        .filter_map(|row| match row.values.get("result_id") { Some(TypedValue::Text(id))=>Some(id.clone()), _=>None }).collect();
    fact_results(storage,source_id).into_iter()
        .filter(|result| !accepted.contains(&result.result_id) && (!result.artifact_refs.is_empty() || result.coverage.complete)).count()
}

/// Every staged fact-extraction result for `source_id`, attempt records
/// included.
pub(super) fn fact_results(storage: &Arc<dyn Storage>, source_id: &str) -> Vec<DerivationResult> {
    storage.row_store().query("derivation_results",Some(&StoragePredicate::And(vec![
        StoragePredicate::Eq(Column::new("derivation_results","source_id"),TypedValue::Text(source_id.into())),
        StoragePredicate::Eq(Column::new("derivation_results","task_id"),TypedValue::Text(FactDerivationAdapter::TASK_ID.into()))])),&[],None,None)
        .unwrap().into_iter().map(|row| match row.values.get("envelope") {
            Some(TypedValue::Blob(bytes)) => serde_json::from_slice(bytes).unwrap(),
            _ => panic!("a result row carries its envelope"),
        }).collect()
}

/// The duty's attempt records for `source_id`: no artifact, coverage not
/// complete.
pub(super) fn attempt_records(storage: &Arc<dyn Storage>, source_id: &str) -> Vec<DerivationResult> {
    fact_results(storage,source_id).into_iter().filter(|result| result.artifact_refs.is_empty() && !result.coverage.complete).collect()
}
