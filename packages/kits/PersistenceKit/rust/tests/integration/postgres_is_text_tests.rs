// codechi:test zit
use crate::common::postgres_storage::postgres_storage;
use crate::common::TestDatabase;
use crate::conformance;
use persistence_kit::dataset_store::{dataset_table_name, DatasetSchema};
use persistence_kit::{Column, ColumnDeclaration, Storage, StorageError, StoragePredicate};
use uuid::Uuid;

#[test]
fn postgres_is_text() {
    let Some(database) = TestDatabase::from_env("postgres_is_text") else { return };
    conformance::is_text("PostgreSQL", &postgres_storage(&database));
}

#[test]
fn postgres_dataset_reads_check_the_projection_before_is_text() {
    let Some(database) = TestDatabase::from_env("postgres_dataset_reads_check_the_projection_before_is_text") else {
        return;
    };
    let storage = postgres_storage(&database);
    let datasets = storage.dataset_store().expect("dataset store");
    let id = Uuid::new_v4();
    let schema = DatasetSchema {
        columns: vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("label")],
        primary_key_column: None,
    };
    datasets.create_dataset(id, &schema, &[]).expect("create_dataset");
    let columns = ["id".to_owned(), "ghost".to_owned()];
    let refused = datasets
        .query_rows(id, Some(&StoragePredicate::IsText(Column::new("", "nope"))), &[], None, None, Some(&columns))
        .expect_err("the read must be refused");
    assert_eq!(refused, StorageError::UndeclaredColumn { table: dataset_table_name(id), column: "ghost".into() });
}
