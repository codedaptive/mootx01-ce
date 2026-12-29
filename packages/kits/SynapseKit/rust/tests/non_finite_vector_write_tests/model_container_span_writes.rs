// codechi:test zit
//! Model replace and reconcile, container, span and ri_representation writes refuse
//! non-finite floats.

use super::*;

#[test]
fn replace_model_vectors_refuses_non_finite() {
    let store = make_store();
    store.add_payloads(&[float_input("kept", &[1.0, 0.0])]).unwrap();
    let batch = [float_input("x", &[1.0, 1.0]), float_input("y", &[f32::INFINITY, 0.0])];
    assert!(is_non_finite(store.replace_model_vectors("f-m", &batch)));
    assert!(stored(&store, "kept", "f-m"));
    assert!(!stored(&store, "x", "f-m"));
}

#[test]
fn reconcile_model_vectors_refuses_non_finite() {
    let store = make_store();
    store.add_payloads(&[float_input("kept", &[1.0, 0.0])]).unwrap();
    let batch = [float_input("x", &[1.0, 1.0]), float_input("y", &[0.0, f32::NAN])];
    assert!(is_non_finite(store.reconcile_model_vectors("f-m", &batch)));
    assert!(stored(&store, "kept", "f-m"));
    assert!(!stored(&store, "x", "f-m"));
}

#[test]
fn container_writes_refuse_non_finite_single_and_batch() {
    let store = make_store();
    let generation = store.serving_generation("span-m").unwrap();
    assert!(is_non_finite(store.upsert_container_vector("n", "span-m", generation, "r1", "1", &[1.0, f32::NAN], NOW)));
    let upsert = |node: &str, values: Vec<f32>| ContainerVectorWrite::Upsert { node_id: node.into(),
        span_model_id: "span-m".into(), span_generation: generation, revision: "r1".into(),
        model_version: "1".into(), coefficients: values };
    assert!(is_non_finite(store.write_container_vectors(
        &[upsert("a", vec![1.0, 0.0]), upsert("b", vec![f32::NEG_INFINITY, 0.0])], NOW)));
    let admitted: HashMap<String, String> =
        ["a", "b", "n"].iter().map(|n| (n.to_string(), "r1".to_string())).collect();
    assert!(store.nearest_containers(&[1.0, 0.0], "span-m", generation, &admitted, 10).unwrap().is_empty());
}

#[test]
fn span_scale_must_be_finite() {
    let store = make_store();
    let span = |scale: f32| SpanVectorInput { index: 0, int8: vec![1, -1], scale, start_word: 0, end_word: 4,
        content_version: "cv".into() };
    let writes = [
        SpanVectorWrite { item_id: "ok".into(), model_id: "s-m".into(), model_version: "1".into(), spans: vec![span(0.1)] },
        SpanVectorWrite { item_id: "bad".into(), model_id: "s-m".into(), model_version: "1".into(), spans: vec![span(f32::NAN)] },
    ];
    assert!(is_non_finite(store.write_span_vectors_batch(&writes, NOW)));
    assert!(store.span_vectors(&["ok", "bad"], "s-m").unwrap().is_empty());
}

#[test]
fn ri_representation_refuses_non_finite() {
    let store = make_store();
    for representation in [RIRepresentation::Fp32_2048, RIRepresentation::Int8_2048, RIRepresentation::Int8_512] {
        let mut vector = vec![0.25f32; representation.dimensions()];
        vector[7] = f32::NAN;
        assert!(is_non_finite(store.add_ri_representation("ri", 0, &vector, representation, NOW)));
        assert!(!stored(&store, "ri", representation.model_id()));
    }
}
