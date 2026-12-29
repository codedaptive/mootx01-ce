//! Shared setup for the R7 cases: the table, the schema and the refusal.

use persistence_kit::error::StorageError;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};

pub(super) fn table(name: &str) -> TableDeclaration {
    TableDeclaration::new(
        name,
        vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("label")],
        vec!["id".to_string()],
    )
}

pub(super) fn schema(tables: Vec<TableDeclaration>) -> SchemaDeclaration {
    SchemaDeclaration::new("SqlIdentifierVectorKit", 1, tables)
}

/// The exact error the declaration check must return for `name`.
pub(super) fn refused(name: &str) -> StorageError {
    StorageError::InvalidIdentifier { name: name.to_string() }
}
