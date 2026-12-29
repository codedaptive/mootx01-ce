// codechi:test zit
use crate::common::add_ghost_column::ADD_GHOST_COLUMN;
use crate::common::sqlite_estate::sqlite_estate;
use persistence_kit::dataset_store::{dataset_table_name, DatasetSchema};
use persistence_kit::{Column, ColumnDeclaration, Storage, StorageError, StoragePredicate};
use uuid::Uuid;

#[test]
fn sqlite_row_reads_check_the_projection_before_is_text() {
    let storage = sqlite_estate(ADD_GHOST_COLUMN);
    let rows = storage.row_store();
    let predicate = StoragePredicate::IsText(Column::new("items", "nope"));
    let columns = ["id", "ghost"];
    let ghost = StorageError::UndeclaredColumn { table: "items".into(), column: "ghost".into() };
    let reads = [
        ("query_projected", rows.query_projected("items", &columns, Some(&predicate), &[], None, None).map(|_| ())),
        (
            "query_projected_skip_corrupt",
            rows.query_projected_skip_corrupt("items", &columns, Some(&predicate), &[], None, None).map(|_| ()),
        ),
    ];
    for (name, result) in reads {
        assert_eq!(result.expect_err(name), ghost, "{name}");
    }
}

#[test]
fn sqlite_row_store_refuses_is_text_on_a_table_with_no_declaration() {
    let storage = sqlite_estate(r#"CREATE TABLE "loose" ("note" TEXT); INSERT INTO "loose" ("note") VALUES ('x')"#);
    let rows = storage.row_store();
    let predicate = StoragePredicate::IsText(Column::new("loose", "note"));
    let refusal = StorageError::UndeclaredColumn { table: "loose".into(), column: "note".into() };
    let reads = [
        ("query", rows.query("loose", Some(&predicate), &[], None, None).map(|_| ())),
        ("count", rows.count("loose", Some(&predicate)).map(|_| ())),
        ("query_skip_corrupt", rows.query_skip_corrupt("loose", Some(&predicate), &[], None, None).map(|_| ())),
    ];
    for (name, result) in reads {
        assert_eq!(result.expect_err(name), refusal, "{name}");
    }
}

#[test]
fn sqlite_dataset_is_text_reads_the_catalog_after_the_projection_check() {
    let storage = sqlite_estate("");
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
