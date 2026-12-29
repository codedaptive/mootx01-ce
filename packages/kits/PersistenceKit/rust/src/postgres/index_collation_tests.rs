// codechi:test zit
use super::*;
use crate::schema::{ColumnDeclaration, IndexCollation, SchemaOperation};
use crate::{Column, GeneratedColumn, GeneratedExpression};

fn schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "IndexCollationTest",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![ColumnDeclaration::text("label"), ColumnDeclaration::int("number")],
            vec![],
        ).with_generated_columns(vec![GeneratedColumn::new(
            "generated_label",
            ColumnType::Text,
            GeneratedExpression::Column("label".into()),
        )])],
    )
}

fn mixed_index() -> IndexDeclaration {
    IndexDeclaration::new(
        "idx_items_mixed",
        "items",
        vec!["label".into(), "number".into(), "generated_label".into()],
    )
}

#[test]
fn collated_index_puts_collate_on_text_keys_only() {
    let index = mixed_index().with_collation(IndexCollation::ByteOrder);
    assert_eq!(
        create_index_sql(&index, &schema()).unwrap(),
        "CREATE INDEX IF NOT EXISTS \"idx_items_mixed\" ON \"items\" (\"label\" COLLATE \"C\", \"number\", \"generated_label\" COLLATE \"C\")",
    );
}

#[test]
fn uncollated_index_ddl_is_unchanged() {
    assert_eq!(
        create_index_sql(&mixed_index(), &schema()).unwrap(),
        "CREATE INDEX IF NOT EXISTS \"idx_items_mixed\" ON \"items\" (\"label\", \"number\", \"generated_label\")",
    );
}

#[test]
fn collated_index_with_no_text_key_is_unchanged() {
    let index = IndexDeclaration::new("idx_items_number", "items", vec!["number".into()])
        .with_collation(IndexCollation::ByteOrder);
    assert_eq!(
        create_index_sql(&index, &schema()).unwrap(),
        "CREATE INDEX IF NOT EXISTS \"idx_items_number\" ON \"items\" (\"number\")",
    );
}

#[test]
fn collated_index_on_undeclared_table_is_unchanged() {
    let index = IndexDeclaration::new("idx_other_label", "other", vec!["label".into()])
        .with_collation(IndexCollation::ByteOrder);
    assert_eq!(
        create_index_sql(&index, &schema()).unwrap(),
        "CREATE INDEX IF NOT EXISTS \"idx_other_label\" ON \"other\" (\"label\")",
    );
}

#[test]
fn collated_partial_unique_index_keeps_where_uncollated() {
    let index = IndexDeclaration::new("idx_items_label_live", "items", vec!["label".into()])
        .unique()
        .with_predicate(StoragePredicate::Eq(
            Column::new("items", "label"),
            TypedValue::Text("live".into()),
        ))
        .with_collation(IndexCollation::ByteOrder);
    assert_eq!(
        create_index_sql(&index, &schema()).unwrap(),
        "CREATE UNIQUE INDEX IF NOT EXISTS \"idx_items_label_live\" ON \"items\" (\"label\" COLLATE \"C\") WHERE \"label\" = 'live'",
    );
}

#[test]
fn add_index_operation_carries_collation() {
    let operation = SchemaOperation::AddIndex(mixed_index().with_collation(IndexCollation::ByteOrder));
    assert_eq!(
        migration_operation_sql(&operation, &schema()).unwrap(),
        vec!["CREATE INDEX IF NOT EXISTS \"idx_items_mixed\" ON \"items\" (\"label\" COLLATE \"C\", \"number\", \"generated_label\" COLLATE \"C\")"],
    );
}

#[test]
fn index_collation_defaults_to_nil() {
    let index = mixed_index();
    assert_eq!(index.collation, None);
    assert_eq!(index.with_collation(IndexCollation::ByteOrder).collation, Some(IndexCollation::ByteOrder));
}
