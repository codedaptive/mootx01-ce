// codechi:test zit
//! The PostgreSQL row WHERE seam's declared-column lookups, without a server.

use super::*;
use crate::{Column, ColumnDeclaration, GeneratedColumn, GeneratedExpression};

#[test]
fn declared_text_column_checks_the_named_table_and_both_column_lists() {
    let schema = SchemaDeclaration::new("text-lookup", 1, vec![
        TableDeclaration::new("items", vec![
            ColumnDeclaration::new("label", ColumnType::Text),
            ColumnDeclaration::new("rank", ColumnType::Int),
        ], vec![]).with_generated_columns(vec![
            GeneratedColumn::new("derived_label", ColumnType::Text, GeneratedExpression::Literal(0)),
            GeneratedColumn::new("derived_rank", ColumnType::Int, GeneratedExpression::Literal(0)),
        ]),
        TableDeclaration::new("other", vec![ColumnDeclaration::new("label", ColumnType::Int)], vec![]),
    ]);
    for (table, column, expected) in [
        ("items", "label", true),
        ("items", "derived_label", true),
        ("items", "rank", false),
        ("items", "derived_rank", false),
        ("items", "unknown", false),
        ("other", "label", false),
        ("unknown", "label", false),
    ] {
        assert_eq!(declared_text_column(Some(&schema), table, column), expected, "{table}.{column}");
    }
    assert!(!declared_text_column(None, "items", "label"));
}

#[test]
fn row_where_sql_continues_after_set_binds_in_tree_order() {
    let predicate = StoragePredicate::And(vec![
        StoragePredicate::Eq(Column::new("items", "label"), TypedValue::Text("z".into())),
        StoragePredicate::Gt(Column::new("items", "rank"), TypedValue::Int(7)),
    ]);
    let mut binds = vec![TypedValue::Text("updated".into())];
    assert_eq!(
        row_where_sql(None, "items", &predicate, &mut binds).unwrap(),
        "(\"label\" = $2 AND \"rank\" > $3)",
    );
    assert_eq!(binds, vec![
        TypedValue::Text("updated".into()),
        TypedValue::Text("z".into()),
        TypedValue::Int(7),
    ]);
}

#[test]
fn row_where_sql_preserves_placeholders_and_literals_after_set_binds() {
    let cases = [
        (
            StoragePredicate::And((1..=10).map(|i| {
                StoragePredicate::Eq(Column::new("items", &format!("c{i}")), TypedValue::Int(i))
            }).collect()),
            vec![TypedValue::Text("set".into())],
            "(\"c1\" = $2 AND \"c2\" = $3 AND \"c3\" = $4 AND \"c4\" = $5 AND \"c5\" = $6 AND \"c6\" = $7 AND \"c7\" = $8 AND \"c8\" = $9 AND \"c9\" = $10 AND \"c10\" = $11)",
            vec![TypedValue::Text("set".into()), TypedValue::Int(1), TypedValue::Int(2),
                 TypedValue::Int(3), TypedValue::Int(4), TypedValue::Int(5), TypedValue::Int(6),
                 TypedValue::Int(7), TypedValue::Int(8), TypedValue::Int(9), TypedValue::Int(10)],
        ),
        (
            StoragePredicate::And(vec![
                StoragePredicate::Eq(Column::new("items", "a"), TypedValue::Int(5)),
                StoragePredicate::Literal(Box::new(StoragePredicate::Eq(
                    Column::new("items", "b"), TypedValue::Text("x$1".into()),
                ))),
            ]),
            vec![TypedValue::Text("set".into()), TypedValue::Int(42)],
            "(\"a\" = $3 AND (\"b\" = 'x$1'))",
            vec![TypedValue::Text("set".into()), TypedValue::Int(42), TypedValue::Int(5)],
        ),
        (
            StoragePredicate::IsNull(Column::new("items", "col")),
            vec![TypedValue::Text("set".into()), TypedValue::Int(42)],
            "\"col\" IS NULL",
            vec![TypedValue::Text("set".into()), TypedValue::Int(42)],
        ),
    ];
    for (predicate, mut binds, expected_sql, expected_binds) in cases {
        assert_eq!(row_where_sql(None, "items", &predicate, &mut binds).unwrap(), expected_sql);
        assert_eq!(binds, expected_binds);
    }
}

#[test]
fn dataset_predicate_compiler_keeps_nested_ranges_uncollated() {
    let column = Column::new("dataset", "label");
    let predicate = StoragePredicate::And(vec![
        StoragePredicate::Lt(column.clone(), TypedValue::Text("B".into())),
        StoragePredicate::Lte(column.clone(), TypedValue::Text("a".into())),
        StoragePredicate::Or(vec![
            StoragePredicate::Not(Box::new(StoragePredicate::Gt(column.clone(), TypedValue::Text("z".into())))),
            StoragePredicate::Gte(column, TypedValue::Text("é".into())),
        ]),
    ]);
    let mut binds = vec![TypedValue::Int(99)];
    assert_eq!(
        compile_predicate(&predicate, &mut binds, &|_| false).unwrap(),
        "(\"label\" < $2 AND \"label\" <= $3 AND (NOT (\"label\" > $4) OR \"label\" >= $5))",
    );
    assert_eq!(binds, vec![
        TypedValue::Int(99), TypedValue::Text("B".into()), TypedValue::Text("a".into()),
        TypedValue::Text("z".into()), TypedValue::Text("é".into()),
    ]);
}

#[test]
fn row_where_sql_refuses_invalid_columns_before_binding() {
    let mut binds = vec![TypedValue::Int(1)];
    let error = row_where_sql(
        None,
        "items",
        &StoragePredicate::Eq(Column::new("items", "bad;name"), TypedValue::Int(2)),
        &mut binds,
    ).unwrap_err();
    assert!(matches!(error, StorageError::InvalidIdentifier { .. }));
    assert_eq!(binds, vec![TypedValue::Int(1)]);
}
