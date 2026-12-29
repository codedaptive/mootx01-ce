// codechi:test rit
//! Dataset filing: quiesced refusal and table cleanup after a failed append.
use super::*;
use super::support::*;

#[test]
fn file_dataset_rejects_quiesced_handle_before_creating_table() {
    let (mut coord, handle) = open_one();
    let dataset_id = Uuid::new_v4();
    let storage = coord
        .storages
        .get(&handle)
        .expect("open estate registers its storage")
        .clone();
    let dataset_store = storage.dataset_store().expect("dataset store");
    coord.quiesce(&handle).expect("quiesce");

    let schema = DatasetSchema {
        columns: vec![persistence_kit::schema::ColumnDeclaration::new(
            "name",
            persistence_kit::types::ColumnType::Text,
        )],
        primary_key_column: None,
    };
    let error = coord
        .file_dataset(
            &handle,
            dataset_id,
            &schema,
            &[],
            vec![DatasetColumnSummary {
                name: "name".to_string(),
                data_type: "TEXT".to_string(),
            }],
            "quiesced filing test",
            None,
            "datasets",
            "agent",
            0,
            "004",
            NOW,
        )
        .expect_err("quiesced filing must fail before DDL");
    assert!(matches!(error, DatasetFilingError::HandleFailed(_)));
    assert!(dataset_store
        .query_rows(dataset_id, None, &[], None, None, None)
        .is_err(), "quiesced filing must not leave a backend table");
}

#[test]
fn file_dataset_drops_table_after_append_failure() {
    let (coord, handle) = open_one();
    let dataset_id = Uuid::new_v4();
    let storage = coord
        .storages
        .get(&handle)
        .expect("open estate registers its storage")
        .clone();
    let dataset_store = storage.dataset_store().expect("dataset store");
    let schema = DatasetSchema {
        columns: vec![persistence_kit::schema::ColumnDeclaration::new(
            "name",
            persistence_kit::types::ColumnType::Text,
        )],
        primary_key_column: None,
    };
    let mut invalid_row = BTreeMap::new();
    invalid_row.insert("bad-key".to_string(), TypedValue::Text("cannot append".to_string()));

    let error = coord
        .file_dataset(
            &handle,
            dataset_id,
            &schema,
            &[invalid_row],
            vec![DatasetColumnSummary {
                name: "name".to_string(),
                data_type: "TEXT".to_string(),
            }],
            "append rollback test",
            None,
            "datasets",
            "agent",
            0,
            "004",
            NOW,
        )
        .expect_err("invalid row key must fail append");
    assert!(matches!(error, DatasetFilingError::AppendFailed(_)));
    assert!(dataset_store
        .query_rows(dataset_id, None, &[], None, None, None)
        .is_err(), "append failure must not leave a backend table");
}
