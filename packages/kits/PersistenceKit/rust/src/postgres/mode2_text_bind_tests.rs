// codechi:test zit
//! PostgreSQL text binds of sealed blobs in protected columns (`pg_bind_value`), without a server.

use super::*;
use crate::generated_column::{GeneratedColumn, GeneratedExpression};
use crate::schema::{ColumnDeclaration, TableDeclaration};

fn schema(column: ColumnDeclaration) -> SchemaDeclaration {
    SchemaDeclaration::new(
        "bind-test", 1,
        vec![TableDeclaration::new("drawers", vec![column], vec![])],
    )
}

fn blob() -> TypedValue {
    TypedValue::Blob(vec![0x00, 0xff, 0x10, 0xab])
}

#[test]
fn sealed_blob_in_protected_text_column_binds_as_lowercase_hex_text() {
    let schema = schema(ColumnDeclaration::text("content"));
    assert_eq!(
        pg_bind_value(Some(&schema), "drawers", "content", &blob(), &EstateEncryptionConfig::row_encryption()),
        TypedValue::Text("\\x00ff10ab".into())
    );
}

#[test]
fn sealed_blob_in_protected_column_binds_as_hex_text_with_no_schema() {
    assert_eq!(
        pg_bind_value(None, "drawers", "content", &blob(), &EstateEncryptionConfig::row_encryption()),
        TypedValue::Text("\\x00ff10ab".into())
    );
}

#[test]
fn sealed_blob_binds_unchanged_when_the_column_is_declared_non_text() {
    let regular = schema(ColumnDeclaration::blob("content"));
    let generated = SchemaDeclaration::new(
        "bind-test", 1,
        vec![TableDeclaration::new("drawers", vec![], vec![]).with_generated_columns(vec![
            GeneratedColumn::new("content", ColumnType::Blob, GeneratedExpression::Literal(0)),
        ])],
    );
    for schema in [&regular, &generated] {
        assert_eq!(pg_bind_value(Some(schema), "drawers", "content", &blob(), &EstateEncryptionConfig::row_encryption()), blob());
    }
}

#[test]
fn blob_binds_unchanged_outside_row_encryption() {
    let schema = schema(ColumnDeclaration::text("content"));
    for config in [EstateEncryptionConfig::plaintext(), EstateEncryptionConfig::full_database()] {
        assert_eq!(pg_bind_value(Some(&schema), "drawers", "content", &blob(), &config), blob());
    }
}

#[test]
fn blob_binds_unchanged_in_an_unprotected_column() {
    let config = EstateEncryptionConfig::row_encryption();
    for (table, column) in [("drawers", "content_hash"), ("kg_facts", "subject")] {
        assert_eq!(pg_bind_value(None, table, column, &blob(), &config), blob());
    }
}

#[test]
fn text_in_a_protected_column_binds_unchanged() {
    let value = TypedValue::Text("plain text".into());
    assert_eq!(pg_bind_value(None, "drawers", "content", &value, &EstateEncryptionConfig::row_encryption()), value);
}
