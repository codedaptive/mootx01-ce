use corpus_kit_providers::ScopedLsaIndex;
use persistence_kit::{Column, StoragePredicate, TypedValue};
use std::collections::BTreeMap;
use synapsekit::VectorPayload;

#[path = "../shadow_reclaim_guard_scoped_lsa_tests/support.rs"]
#[allow(dead_code)]
mod fixture;

#[test]
fn reclaim_reads_serving_vectors_through_synapse() {
    let mut results = Vec::new();
    for (column, value, expected_generation) in [
        ("vector_index", Some(TypedValue::Int(-1)), 1),
        ("kind", Some(TypedValue::Int(99)), 1),
        ("", None, 2),
    ] {
        let (config, _scratch) = fixture::scratch_configuration();
        let (storage, vectors) = fixture::open(&config);
        vectors.begin_shadow_generation(&["lsa-v1"]).unwrap();
        vectors.add_payload("item-a", 0, &VectorPayload::from_f32(&[0.25, 0.5, 0.75, 1.0]), "lsa-v1", "1.1.0", fixture::NOW_MILLIS).unwrap();
        vectors.publish_shadow_generation(&["lsa-v1"]).unwrap();
        let rows = storage.row_store();
        let predicate = StoragePredicate::Eq(Column::new("vectors", "model_id"), TypedValue::Text("lsa-v1".into()));
        if let Some(value) = value {
            assert_eq!(rows.update("vectors", BTreeMap::from([(column.into(), value)]), &predicate).unwrap(), 1);
        }
        let before: Vec<_> = rows.query("vectors", Some(&predicate), &[], None, None).unwrap().into_iter().map(|r| r.values).collect();
        let registry: Vec<_> = rows.query("vector_generations", None, &[], None, None).unwrap().into_iter().map(|r| r.values).collect();
        let result = ScopedLsaIndex::new(storage.clone(), vectors.clone()).reclaim_estate_lsa();
        let after: Vec<_> = rows.query("vectors", Some(&predicate), &[], None, None).unwrap().into_iter().map(|r| r.values).collect();
        let registry_after: Vec<_> = rows.query("vector_generations", None, &[], None, None).unwrap().into_iter().map(|r| r.values).collect();
        let generation = vectors.serving_generation("lsa-v1").unwrap();
        let building = vectors.building_shadow_generations().unwrap();
        let serving_count = rows.count("vectors", Some(&StoragePredicate::all(vec![predicate, StoragePredicate::Eq(Column::new("vectors", "generation"), TypedValue::Int(expected_generation))]))).unwrap();
        results.push((column, result, before, after, registry, registry_after, generation, building, serving_count, expected_generation));
    }
    for (column, result, before, after, registry, registry_after, generation, building, serving_count, expected_generation) in results {
        assert!(result.is_ok(), "reclaim {column}: {result:?}");
        assert!(building.is_empty(), "building shadow for {column}: {building:?}");
        assert_eq!(generation, expected_generation, "serving generation for {column}");
        if expected_generation == 1 {
            assert_eq!(after, before, "undecodable row changed for {column}");
            assert_eq!(registry_after, registry, "registry changed for {column}");
        } else {
            assert_eq!(serving_count, 0, "new serving generation must be empty");
            assert_eq!(registry_after.len(), 1, "registry row must survive publish");
        }
    }
}
