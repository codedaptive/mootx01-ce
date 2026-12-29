// codechi:test zit
use super::*;


#[test]
fn owner_failing_batch_inside_committing_bracket() {
    use persistence_kit::dataset_store::DatasetSchema;
    let fx = sqlite_fixture();
    let datasets = fx.storage.dataset_store().unwrap();
    let id = Uuid::new_v4();
    datasets
        .create_dataset(
            id,
            &DatasetSchema { columns: vec![ColumnDeclaration::text("name")], primary_key_column: Some("name".into()) },
            &[],
        )
        .unwrap();
    let outer = Uuid::new_v4();
    let dup = BTreeMap::from([("name".to_string(), TypedValue::Text("dup".into()))]);
    fx.storage
        .transaction(IsolationLevel::Serializable, &mut |txn| {
            txn.row_store().insert("items", row(outer, "outer"))?;
            let failed = datasets.append_rows(id, &[dup.clone(), dup.clone()]);
            assert!(matches!(failed, Err(StorageError::DuplicateKey { .. })), "the batch must fail on its duplicate key: {failed:?}");
            Ok(())
        })
        .unwrap();
    assert_eq!(val(&fx.storage, outer).as_deref(), Some("outer"));
    assert!(datasets.query_rows(id, None, &[], None, None, None).unwrap().is_empty(), "the failed batch leaves no row");
}
