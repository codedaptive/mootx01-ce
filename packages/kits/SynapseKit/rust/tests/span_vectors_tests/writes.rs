// codechi:test rit
//! Span rows: round trip in index order, the strict snapshot, replace never appends.

use super::*;

#[test]
fn three_spans_round_trip_in_index_order() {
    let (store, _storage) = make_store();
    let spans = vec![
        span(2, vec![127, -127, 0, 5], 0.0078, 60, 120),
        span(0, vec![1, -1, 2, -2], 0.5, 0, 60),
        span(1, vec![-128, 127, 64, -64], 0.25, 30, 90),
    ];
    store
        .write_span_vectors("item-a", "minilm-l6-v2-w60", "r1", &spans, NOW)
        .expect("write");
    let rows = store
        .span_vectors(&["item-a", "item-missing"], "minilm-l6-v2-w60")
        .expect("read");
    assert_eq!(rows.keys().cloned().collect::<Vec<_>>(), vec!["item-a".to_string()]);
    let got = &rows["item-a"];
    assert_eq!(got.iter().map(|r| r.index).collect::<Vec<_>>(), vec![0, 1, 2]);
    assert_eq!(got[1].int8, vec![-128, 127, 64, -64], "two's-complement bytes survive the BLOB");
    assert_eq!(got[1].scale, 0.25);
    assert_eq!((got[2].start_word, got[2].end_word), (60, 120));
    assert_eq!(got[2].content_version, "cv-2");
    assert!(store.span_vectors(&["item-a"], "minilm-l6-v2-w150").unwrap().is_empty());
}

#[test]
fn strict_snapshot_keeps_malformed_row_and_receipt_rejects_generation_flip() {
    use synapsekit::engine::payload::VectorKind;

    let (store, storage) = make_store();
    let model = "minilm-l6-v2-w60";
    store
        .write_span_vectors(
            "strict-item", model, "r1",
            &[
                span(0, vec![1, 2, 3, 4], 1.0, 0, 4),
                span(1, vec![5, 6, 7, 8], 1.0, 2, 6),
                span(2, vec![9, 10, 11, 12], 1.0, 4, 8),
            ],
            NOW,
        )
        .unwrap();
    let predicate = StoragePredicate::And(vec![
        StoragePredicate::Eq(persistence_kit::Column::new("vectors", "item_id"), TypedValue::Text("strict-item".into())),
        StoragePredicate::Eq(persistence_kit::Column::new("vectors", "model_id"), TypedValue::Text(model.into())),
        StoragePredicate::Eq(persistence_kit::Column::new("vectors", "vector_index"), TypedValue::Int(1)),
        StoragePredicate::Eq(persistence_kit::Column::new("vectors", "kind"), TypedValue::Int(VectorKind::Int8.raw())),
        StoragePredicate::Eq(persistence_kit::Column::new("vectors", "generation"), TypedValue::Int(0)),
    ]);
    storage.row_store().delete("vectors", &predicate).unwrap();
    let mut malformed = BTreeMap::new();
    malformed.insert("id".to_string(), TypedValue::Uuid(Uuid::new_v4()));
    malformed.insert("item_id".to_string(), TypedValue::Text("strict-item".into()));
    malformed.insert("vector_index".to_string(), TypedValue::Int(1));
    malformed.insert("model_id".to_string(), TypedValue::Text(model.into()));
    malformed.insert("model_version".to_string(), TypedValue::Text("r1".into()));
    malformed.insert("kind".to_string(), TypedValue::Int(VectorKind::Int8.raw()));
    malformed.insert("dim".to_string(), TypedValue::Int(4));
    malformed.insert("payload".to_string(), TypedValue::Blob(vec![5, 6, 7, 8]));
    malformed.insert("scale".to_string(), TypedValue::Float(1.0));
    malformed.insert("filed_at".to_string(), TypedValue::Timestamp(NOW));
    malformed.insert("ext".to_string(), TypedValue::Text("not-json".into()));
    malformed.insert("generation".to_string(), TypedValue::Int(0));
    storage.row_store().insert("vectors", malformed).unwrap();

    let receipt = store.strict_span_vector_snapshot(&["strict-item"], model).unwrap();
    assert_eq!(receipt.serving_generation, 0);
    assert_eq!(receipt.rows["strict-item"].iter().map(|row| row.index).collect::<Vec<_>>(), vec![0, 2]);
    assert_eq!(receipt.malformed_rows, vec![StrictSpanVectorMalformedRow {
        item_id: "strict-item".to_string(), index: Some(1),
    }]);
    assert_eq!(store.span_vectors(&["strict-item"], model).unwrap()["strict-item"].len(), 2,
        "the tolerant API continues to skip malformed rows");
    assert!(store.revalidates_strict_span_vector_snapshot(&receipt).unwrap());

    store.begin_shadow_generation(&[model]).unwrap();
    store.publish_shadow_generation(&[model]).unwrap();
    assert!(!store.revalidates_strict_span_vector_snapshot(&receipt).unwrap());
}

#[test]
fn second_write_replaces_never_appends() {
    let (store, _storage) = make_store();
    let model = "minilm-l6-v2-w60";
    store
        .write_span_vectors(
            "item-b",
            model,
            "r1",
            &[
                span(0, vec![1, 2], 1.0, 0, 60),
                span(1, vec![3, 4], 1.0, 30, 90),
                span(2, vec![5, 6], 1.0, 60, 100),
            ],
            NOW,
        )
        .unwrap();
    store
        .write_span_vectors(
            "item-b",
            model,
            "r1",
            &[span(0, vec![9, 9], 2.0, 0, 40), span(1, vec![8, 8], 2.0, 20, 55)],
            NOW,
        )
        .unwrap();
    let got = store.span_vectors(&["item-b"], model).unwrap().remove("item-b").unwrap();
    assert_eq!(got.len(), 2, "stale span 2 must not survive the replace");
    assert_eq!(got.iter().map(|r| r.int8.clone()).collect::<Vec<_>>(), vec![vec![9, 9], vec![8, 8]]);
    assert_eq!(got.iter().map(|r| r.end_word).collect::<Vec<_>>(), vec![40, 55]);
    // Malformed input (mixed dims) is rejected before any row changes.
    let err = store.write_span_vectors(
        "item-b",
        model,
        "r1",
        &[span(0, vec![1, 2], 1.0, 0, 60), span(1, vec![1, 2, 3], 1.0, 30, 90)],
        NOW,
    );
    assert!(err.is_err());
    let after = store.span_vectors(&["item-b"], model).unwrap().remove("item-b").unwrap();
    assert_eq!(after.len(), 2, "a rejected write leaves the prior span set in place");
    store.delete_span_vectors("item-b", model).unwrap();
    assert!(store.span_vectors(&["item-b"], model).unwrap().is_empty());
}
