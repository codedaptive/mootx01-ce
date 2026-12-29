// codechi:test rit
//! Vector, span, shadow publish and HNSW persist writes use the block handle.

use super::*;

#[test]
fn vector_writes_use_the_block_handle() {
    let (base, wrapped) = storages();
    let store = VectorStore::new(wrapped, None);
    store.replace_model_vectors("model-a", &[input("a", "model-a"), input("b", "model-a")]).unwrap();
    assert_eq!(count(&base, "vectors"), 2);
    let (removed, _) = store.reconcile_model_vectors("model-a", &[input("a", "model-a")]).unwrap();
    assert_eq!(removed, 1);
    assert_eq!(count(&base, "vectors"), 1);
    store.delete_vectors(&[VectorExactKey::new("a", 0, "model-a")]).unwrap();
    assert_eq!(count(&base, "vectors"), 0);
}

#[test]
fn span_writes_use_the_block_handle() {
    let (base, wrapped) = storages();
    let store = VectorStore::new(wrapped, None);
    let spans = vec![SpanVectorInput {
        index: 0,
        int8: vec![1, -1, 2, -2],
        scale: 0.5,
        start_word: 0,
        end_word: 60,
        content_version: "cv-0".to_string(),
    }];
    store.write_span_vectors("item-a", "minilm-l6-v2-w60", "r1", &spans, NOW).unwrap();
    assert_eq!(count(&base, "vectors"), 1);
}

#[test]
fn shadow_publish_uses_the_block_handle() {
    let (base, wrapped) = storages();
    let store = VectorStore::new(wrapped, None);
    let shadow = store.begin_shadow_generation(&["model-a"]).unwrap();
    store.publish_shadow_generation(&["model-a"]).unwrap();
    let rows = base.row_store().query("vector_generations", None, &[], None, None).unwrap();
    assert_eq!(
        rows.first().and_then(|r| r.get("serving_generation")).cloned(),
        Some(persistence_kit::TypedValue::Int(shadow["model-a"]))
    );
}

#[test]
fn hnsw_persist_uses_the_block_handle() {
    let (base, wrapped) = storages();
    let store = VectorStore::open_with_hnsw_threshold(wrapped, 2).unwrap();
    for i in 0..4 {
        store
            .add_payload(&format!("item-{i}"), 0, &VectorPayload::from_f32(&[i as f32, 1.0, (i % 2) as f32]),
                         "model-h", "1", NOW)
            .unwrap();
    }
    store.rebuild_hnsw_index("model-h").unwrap();
    assert!(count(&base, "hnsw_graph") > 0);
}
