// codechi:test zit
//! Server-free SQL checks for text range predicates on RowStore declarations.

use super::*;
use crate::{Column, ColumnDeclaration, GeneratedColumn, GeneratedExpression};

fn schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "TextRangeTest",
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

#[test]
fn range_on_declared_text_column_compiles_with_collate_c() {
    let column = Column::new("items", "label");
    let value = TypedValue::Text("B".into());
    let schema = schema();
    for (predicate, expected) in [
        (StoragePredicate::Lt(column.clone(), value.clone()), "\"label\" COLLATE \"C\" < $1"),
        (StoragePredicate::Lte(column.clone(), value.clone()), "\"label\" COLLATE \"C\" <= $1"),
        (StoragePredicate::Gt(column.clone(), value.clone()), "\"label\" COLLATE \"C\" > $1"),
        (StoragePredicate::Gte(column.clone(), value.clone()), "\"label\" COLLATE \"C\" >= $1"),
    ] {
        let mut binds = Vec::new();
        assert_eq!(row_where_sql(Some(&schema), "items", &predicate, &mut binds).unwrap(), expected);
        assert_eq!(binds, vec![value.clone()]);
    }
}

#[test]
fn range_on_generated_text_column_compiles_with_collate_c() {
    let predicate = StoragePredicate::Gt(
        Column::new("items", "generated_label"), TypedValue::Text("a".into()),
    );
    let (sql, binds) = select_sql(Some(&schema()), "\"id\"", "items", Some(&predicate), &[], None, None).unwrap();
    assert_eq!(sql, "SELECT \"id\" FROM \"items\" WHERE \"generated_label\" COLLATE \"C\" > $1");
    assert_eq!(binds, vec![TypedValue::Text("a".into())]);
}

#[test]
fn range_inside_and_or_not_compiles_with_collate_c() {
    let predicate = StoragePredicate::And(vec![
        StoragePredicate::Or(vec![
            StoragePredicate::Not(Box::new(StoragePredicate::Lt(
                Column::new("items", "label"), TypedValue::Text("B".into()),
            ))),
            StoragePredicate::Gte(Column::new("items", "generated_label"), TypedValue::Text("z".into())),
        ]),
        StoragePredicate::Eq(Column::new("items", "number"), TypedValue::Int(7)),
    ]);
    let mut binds = vec![TypedValue::Int(1), TypedValue::Text("set".into())];
    assert_eq!(
        row_where_sql(Some(&schema()), "items", &predicate, &mut binds).unwrap(),
        "((NOT (\"label\" COLLATE \"C\" < $3) OR \"generated_label\" COLLATE \"C\" >= $4) AND \"number\" = $5)",
    );
    assert_eq!(binds, vec![
        TypedValue::Int(1), TypedValue::Text("set".into()), TypedValue::Text("B".into()),
        TypedValue::Text("z".into()), TypedValue::Int(7),
    ]);
}

#[test]
fn range_on_non_text_column_compiles_without_collate() {
    let column = Column::new("items", "number");
    let schema = schema();
    for (predicate, expected) in [
        (StoragePredicate::Lt(column.clone(), TypedValue::Int(7)), "\"number\" < $1"),
        (StoragePredicate::Lte(column.clone(), TypedValue::Int(7)), "\"number\" <= $1"),
        (StoragePredicate::Gt(column.clone(), TypedValue::Int(7)), "\"number\" > $1"),
        (StoragePredicate::Gte(column.clone(), TypedValue::Int(7)), "\"number\" >= $1"),
    ] {
        let mut binds = Vec::new();
        assert_eq!(row_where_sql(Some(&schema), "items", &predicate, &mut binds).unwrap(), expected);
        assert_eq!(binds, vec![TypedValue::Int(7)]);
    }
}

#[test]
fn range_on_undeclared_column_or_table_compiles_without_collate() {
    let schema = schema();
    for (schema, table, column, expected) in [
        (Some(&schema), "items", "extra", "\"extra\" < $1"),
        (Some(&schema), "other", "label", "\"label\" < $1"),
        (None, "items", "label", "\"label\" < $1"),
    ] {
        let predicate = StoragePredicate::Lt(Column::new(table, column), TypedValue::Text("a".into()));
        let mut binds = Vec::new();
        assert_eq!(row_where_sql(schema, table, &predicate, &mut binds).unwrap(), expected);
        assert_eq!(binds, vec![TypedValue::Text("a".into())]);
    }
}

#[test]
fn equality_in_and_like_on_text_column_compile_unchanged() {
    let column = Column::new("items", "label");
    let predicate = StoragePredicate::And(vec![
        StoragePredicate::Eq(column.clone(), TypedValue::Text("B".into())),
        StoragePredicate::Neq(column.clone(), TypedValue::Text("a".into())),
        StoragePredicate::In(column.clone(), vec![TypedValue::Text("x".into()), TypedValue::Text("y".into())]),
        StoragePredicate::LikePattern(column, "Ab%".into(), None),
    ]);
    let mut binds = Vec::new();
    assert_eq!(
        row_where_sql(Some(&schema()), "items", &predicate, &mut binds).unwrap(),
        "(\"label\" = $1 AND \"label\" != $2 AND \"label\" IN ($3, $4) AND translate(\"label\", 'ABCDEFGHIJKLMNOPQRSTUVWXYZ', 'abcdefghijklmnopqrstuvwxyz') LIKE $5 ESCAPE '\\')",
    );
    assert_eq!(binds, vec![
        TypedValue::Text("B".into()), TypedValue::Text("a".into()),
        TypedValue::Text("x".into()), TypedValue::Text("y".into()), TypedValue::Text("ab%".into()),
    ]);
}

#[test]
fn literal_range_on_text_column_compiles_unchanged() {
    let predicate = StoragePredicate::Literal(Box::new(StoragePredicate::Lt(
        Column::new("items", "label"), TypedValue::Text("O'Brien".into()),
    )));
    let mut binds = vec![TypedValue::Int(42)];
    assert_eq!(
        row_where_sql(Some(&schema()), "items", &predicate, &mut binds).unwrap(),
        "(\"label\" < 'O''Brien')",
    );
    assert_eq!(binds, vec![TypedValue::Int(42)]);
}
