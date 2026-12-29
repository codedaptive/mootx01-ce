use super::*;

/// Expunge's owed cleanup deletes an undecodable covered vector row in either UUID spelling, for a bad index or a non-text model.
#[test]
fn expunge_deletes_undecodable_covered_vector() {
    let _guard = shared_lock();
    let mut results = Vec::new();
    for upper in [false, true] {
        for (column, value) in [
            ("vector_index", TypedValue::Int(-1)),
            ("model_id", TypedValue::Blob(vec![0xFF])),
        ] {
            let device = Device::open("erasure-corrupt-vector");
            device.corpus.ingest(TEXT_X, SOURCE_S, T_INGEST).expect("ingest chunk");
            let id = device.chunk_ids(SOURCE_S)[0].to_string();
            let rows = device.storage.row_store();
            let predicate = StoragePredicate::all(vec![
                StoragePredicate::Eq(Column::new("vectors", "item_id"), TypedValue::Text(id.clone())),
                StoragePredicate::Eq(Column::new("vectors", "vector_index"), TypedValue::Int(0)),
            ]);
            let spelling = if upper { id.to_uppercase() } else { id.clone() };
            let changed = rows.update("vectors", BTreeMap::from([
                ("item_id".into(), TypedValue::Text(spelling.clone())),
                (column.into(), value),
            ]), &predicate).expect("corrupt covered vector");
            assert!(changed > 0, "no vector row to corrupt for {spelling} {column}");
            let result = device.corpus.expunge(SOURCE_S, T_EXPUNGE);
            let remaining = rows.query("vectors", Some(&StoragePredicate::In(
                Column::new("vectors", "item_id"),
                vec![TypedValue::Text(id.clone()), TypedValue::Text(id.to_uppercase())],
            )), &[], None, None).expect("read remaining vector rows");
            results.push((spelling, column, result, remaining.len()));
        }
    }
    for (spelling, column, result, remaining) in results {
        assert!(result.is_ok(), "expunge {spelling} with bad {column}: {result:?}");
        assert_eq!(remaining, 0, "remaining vectors for {spelling} with bad {column}");
    }
}
