//! Every forward, write form, as-of read, participant, ordinary call and extension reader the tests sweep.

use super::*;
use persistence_kit::GroupKey;

pub(super) fn every_forward(rows: &Arc<dyn RowStore>) -> Vec<(&'static str, StorageResult<()>)> {
    let t = CALLER_TABLE;
    let all = StoragePredicate::IsTrue;
    vec![
        ("insert", rows.insert(t, token_values("forward-insert", 1)).map(drop)),
        ("upsert", rows.upsert(t, token_values("forward-upsert", 1), &token_key()).map(drop)),
        ("update", rows.update(t, token_values("forward-update", 2), &all).map(drop)),
        ("delete", rows.delete(t, &all).map(drop)),
        ("insert_sync", rows.insert_sync(t, token_values("forward-insert-sync", 1)).map(drop)),
        ("upsert_sync", rows.upsert_sync(t, token_values("forward-upsert-sync", 1), &token_key()).map(drop)),
        ("delete_sync", rows.delete_sync(t, &all).map(drop)),
        ("query", rows.query(t, None, &[], None, None).map(drop)),
        ("query_projected", rows.query_projected(t, &["name"], None, &[], None, None).map(drop)),
        ("count", rows.count(t, None).map(drop)),
        ("count_grouped", rows.count_grouped(t, &GroupKey::Column("name".to_string()), None).map(drop)),
        (
            "query_projected_skip_corrupt",
            rows.query_projected_skip_corrupt(t, &["name"], None, &[], None, None).map(drop),
        ),
        ("query_skip_corrupt", rows.query_skip_corrupt(t, None, &[], None, None).map(drop)),
        ("query_as_of", rows.query_as_of(t, None, &[], None, None, None).map(drop)),
        ("query_projected_as_of", rows.query_projected_as_of(t, &["name"], None, &[], None, None, None).map(drop)),
        ("query_skip_corrupt_as_of", rows.query_skip_corrupt_as_of(t, None, &[], None, None, None).map(drop)),
    ]
}

/// Calls each write form once on `rows` against `table`.
pub(super) fn write_forms(rows: &Arc<dyn RowStore>, table: &str) -> Vec<(&'static str, StorageResult<()>)> {
    let values = || BTreeMap::from([("model_id".to_string(), TypedValue::Text(MODEL.to_string()))]);
    let key = vec!["model_id".to_string()];
    let all = StoragePredicate::IsTrue;
    vec![
        ("insert", rows.insert(table, values()).map(drop)),
        ("upsert", rows.upsert(table, values(), &key).map(drop)),
        ("update", rows.update(table, values(), &all).map(drop)),
        ("delete", rows.delete(table, &all).map(drop)),
        ("insert_sync", rows.insert_sync(table, values()).map(drop)),
        ("upsert_sync", rows.upsert_sync(table, values(), &key).map(drop)),
        ("delete_sync", rows.delete_sync(table, &all).map(drop)),
    ]
}

/// The three as-of reads on `rows` at coordinate `at`.
pub(super) fn as_of_reads(rows: &Arc<dyn RowStore>, at: Option<AsOfCoordinate>) -> Vec<(&'static str, StorageResult<()>)> {
    let t = CALLER_TABLE;
    vec![
        ("query_as_of", rows.query_as_of(t, None, &[], None, None, at).map(drop)),
        ("query_projected_as_of", rows.query_projected_as_of(t, &["name"], None, &[], None, None, at).map(drop)),
        ("query_skip_corrupt_as_of", rows.query_skip_corrupt_as_of(t, None, &[], None, None, at).map(drop)),
    ]
}

pub(super) fn past() -> Option<AsOfCoordinate> {
    Some(AsOfCoordinate::AsOf(HLC::new(1, 0, 0)))
}

/// Every participant once on `rows`, with the smallest input each accepts.
pub(super) fn every_participant(rig: &Rig, rows: &Arc<dyn RowStore>, empty: bool) -> Vec<(&'static str, Result<(), SynapseKitError>)> {
    let models: &[&str] = if empty { &[] } else { &[MODEL] };
    let batch = if empty { Vec::new() } else { inputs(MODEL, "participant", 50, 1) };
    vec![
        ("begin_shadow_generation_into", rig.store.begin_shadow_generation_into(models, rows).map(drop)),
        ("publish_shadow_registry_into", rig.store.publish_shadow_registry_into(models, rows)),
        ("clear_owned_shadow_generation_into", rig.store.clear_owned_shadow_generation_into(MODEL, 1, rows).map(drop)),
        ("abandon_shadow_generation_into", rig.store.abandon_shadow_generation_into(models, rows).map(drop)),
        ("add_payloads_into", rig.store.add_payloads_into(&batch, rows)),
        ("register_claim_into", rig.claims.register_claim_into(CONSUMER, &claim_key(), NOW_MS, rows)),
        ("release_claim_into", rig.claims.release_claim_into(CONSUMER, &claim_key(), rows)),
    ]
}

/// Every ordinary entry this suite fences, called once each.
pub(super) fn ordinary_calls(rig: &Rig) -> Vec<(&'static str, Result<(), SynapseKitError>)> {
    let store = &rig.store;
    vec![
        ("add_payloads", store.add_payloads(&inputs(MODEL, "ordinary", 60, 1))),
        (
            "add_payload",
            store.add_payload("ordinary-one", 0, &VectorPayload::from_engram(&engram(61)), MODEL, "1.0.0", FILED_AT),
        ),
        ("serving_generation", store.serving_generation(MODEL).map(drop)),
        ("building_shadow_generations", store.building_shadow_generations().map(drop)),
        ("find_nearest", store.find_nearest(&engram(60), MODEL, 3).map(drop)),
        ("find_nearest_float", store.find_nearest_float(&float_vector(1), MODEL, 3, FloatMetric::Cosine).map(drop)),
        ("begin_shadow_generation", store.begin_shadow_generation(&[OTHER_MODEL]).map(drop)),
        ("publish_shadow_generation", store.publish_shadow_generation(&[OTHER_MODEL])),
        ("abandon_shadow_generation", store.abandon_shadow_generation(&[OTHER_MODEL]).map(drop)),
        ("reclaim_superseded_generations", store.reclaim_superseded_generations(None).map(drop)),
        ("publish_resident_index", store.publish_resident_index()),
        ("rebuild_hnsw_index", store.rebuild_hnsw_index(MODEL)),
        ("hnsw_graph_row_count", store.hnsw_graph_row_count(MODEL).map(drop)),
        ("get_payload", store.get_payload("ordinary", 0, MODEL).map(drop)),
        ("delete_vectors", store.delete_vectors(&[VectorExactKey::new("ordinary", 0, MODEL)])),
        ("register_claim", rig.claims.register_claim(CONSUMER, &claim_key(), NOW_MS)),
        ("release_claim", rig.claims.release_claim(CONSUMER, &claim_key())),
        ("claimants", rig.claims.claimants(&claim_key()).map(drop)),
    ]
}

/// The extension readers (span, container, direct-span and centroid files).
pub(super) fn extension_reads(rig: &Rig) -> Vec<(&'static str, Result<(), SynapseKitError>)> {
    let store = &rig.store;
    let admitted: HashSet<String> = HashSet::from(["item".to_string()]);
    vec![
        ("span_vectors", store.span_vectors(&["item"], MODEL).map(drop)),
        ("centroid_contributions", store.centroid_contributions(&["item".to_string()]).map(drop)),
        ("nearest_spans", store.nearest_spans(&float_vector(2), MODEL, &admitted, &HashMap::new(), 5).map(drop)),
        ("nearest_containers", store.nearest_containers(&float_vector(2), MODEL, 0, &HashMap::new(), 5).map(drop)),
        ("vectors_for_item", store.vectors_for_item("item").map(drop)),
        ("vectors_for_item_ids", store.vectors_for_item_ids(&["item".to_string()], MODEL, 0).map(drop)),
        ("recent_item_ids", store.recent_item_ids(5).map(drop)),
        ("find_by_keyword", store.find_by_keyword("item", 5).map(drop)),
    ]
}

// MARK: - Helpers shared by the behaviour files

/// `vectors` spelled VeCtOrS: every other letter upper case.
pub(super) fn mixed_case(table: &str) -> String {
    table
        .chars()
        .enumerate()
        .map(|(i, c)| if i % 2 == 0 { c.to_ascii_uppercase() } else { c })
        .collect()
}
