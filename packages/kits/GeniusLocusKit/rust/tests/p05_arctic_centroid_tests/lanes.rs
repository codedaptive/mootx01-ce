// codechi:test rit
use locus_kit::filter::Filter;

use super::support::{environment, NOW};

#[test]
fn serving_binary_float_and_scoped_lsa_lanes_fold_and_update_independently() {
    use synapsekit::VectorPayload;
    use persistence_kit::TypedValue;
    let (fixture, coordinator, handle, vectors, captured, storage) = environment();
    let ids: Vec<String> = fixture.rooms[0].sources.iter().filter(|s| s.eligible).map(|s| captured[&s.key].clone()).collect();
    assert_eq!(ids.len(), 3);
    for id in &ids {
        vectors.add_payload(id, 0, &VectorPayload { kind: synapsekit::VectorKind::Binary, dim: 256, bytes: { let mut b = vec![0; 32]; b[0] = 1; b }, scale: None }, "ri-centroid-test", "1", NOW).unwrap();
        vectors.add_payload(id, 1, &VectorPayload { kind: synapsekit::VectorKind::Float32, dim: 2, bytes: [1.0f32, 2.0].iter().flat_map(|v| v.to_le_bytes()).collect(), scale: None }, "ri-centroid-test", "1", NOW).unwrap();
        vectors.add_payload(id, 1, &VectorPayload { kind: synapsekit::VectorKind::Float32, dim: 2, bytes: [9.0f32, 9.0].iter().flat_map(|v| v.to_le_bytes()).collect(), scale: None }, "lsa-v1/alien-wing", "1", NOW).unwrap();
    }
    coordinator.rebuild_all_container_centroid_lanes(&handle, NOW, 10_000).unwrap();
    // Observable kind-3 rows prove every representation got its own projection.
    let rows = storage.row_store().query("vectors", None, &[], None, None).unwrap();
    let ri_containers = rows.iter().filter(|r| r.get("kind") == Some(&TypedValue::Int(3)) && matches!(r.get("model_id"), Some(TypedValue::Text(m)) if m.starts_with("ri-centroid-test:container:"))).count();
    assert!(ri_containers >= 4);
    assert!(!rows.iter().any(|r| r.get("kind") == Some(&TypedValue::Int(3)) && matches!(r.get("model_id"), Some(TypedValue::Text(m)) if m.starts_with("lsa-v1/alien-wing:container:"))));
    coordinator.remove_container_centroid_sources(&handle, &[ids[0].clone()], NOW).unwrap();
    vectors.add_payload(&ids[0], 1, &VectorPayload { kind: synapsekit::VectorKind::Float32, dim: 2, bytes: [4.0f32, 2.0].iter().flat_map(|v| v.to_le_bytes()).collect(), scale: None }, "ri-centroid-test", "1", NOW).unwrap();
    // The owned-resource callback must work while the coordinator remains borrowed.
    let callback = coordinator.container_centroid_fold_callback(&handle).unwrap();
    callback(&[ids[0].clone()], NOW).unwrap();
    let updated = storage.row_store().query("vectors", None, &[], None, None).unwrap();
    let updated_mean: Vec<u8> = [2.0f32, 2.0].iter().flat_map(|v| v.to_le_bytes()).collect();
    assert!(updated.iter().any(|r| r.get("kind") == Some(&TypedValue::Int(3)) && r.get("payload") == Some(&TypedValue::Blob(updated_mean.clone()))));
    // delete_vector removes slot 0 only. Remove both slots to exercise missing
    // prior contributions in every test-model lane, including float slot 1.
    vectors.delete_all_vectors(&ids[0], "ri-centroid-test").unwrap();
    let remaining = vectors.centroid_contributions(&[ids[0].clone()]).unwrap();
    assert!(!remaining.iter().any(|row| row.model_id == "ri-centroid-test"));
    coordinator.remove_container_centroid_sources(&handle, &[ids[0].clone()], NOW).unwrap();
    let removed = storage.row_store().query("vectors", None, &[], None, None).unwrap();
    assert!(!removed.iter().any(|r| r.get("kind") == Some(&TypedValue::Int(3)) && matches!(r.get("model_id"), Some(TypedValue::Text(m)) if m.starts_with("ri-centroid-test:container:"))));
}

#[test]
fn targeted_centroids_preserve_siblings_and_reject_scope_budget_before_publication() {
    use genius_locus_kit::signal_read::{SignalScope, SignalSelector, SignalKind, SignalReadRequest};
    let (fixture, coordinator, handle, _, _, _) = environment();
    coordinator.rebuild_container_centroids(&handle, NOW / 1000, 10_000).unwrap();
    let before = coordinator.query_container_signal(&handle, &fixture.query, &Filter::All(vec![]), 16, None).unwrap();
    let recovery = before.items.iter().find(|item| item.container.as_ref()
        .is_some_and(|meta| meta.distinct_source_count == 3 && meta.span_count == 7)).unwrap();
    let sibling = before.items.iter().find(|item| item.container.as_ref()
        .is_some_and(|meta| meta.distinct_source_count == 4 && meta.span_count == 5)).unwrap().clone();
    let scope = SignalScope::Room(recovery.id.clone());
    assert!(coordinator.rebuild_container_centroids_scoped(&handle, scope.clone(), NOW, 1).is_err());
    let built = coordinator.rebuild_container_centroids_scoped(&handle, scope.clone(), NOW, 16).unwrap();
    assert!(built.published > 0);
    let scoped = coordinator.query_signal(&handle, SignalReadRequest { query: fixture.query.clone(),
        signal: SignalSelector { kind: SignalKind::Centroid, model: "arctic".into(), scope: scope.clone() },
        mode: "only".into(), filter: Filter::All(vec![]), limit: 8, budget: Some(16) }, NOW).unwrap();
    assert_eq!(scoped.read_receipt.scope, scope);
    assert_eq!(scoped.items.len(), 1);
    assert_eq!(scoped.items[0].id, recovery.id);
    let after = coordinator.query_container_signal(&handle, &fixture.query, &Filter::All(vec![]), 16, None).unwrap();
    assert_eq!(after.items.iter().find(|item| item.id == sibling.id).unwrap(), &sibling);
}
