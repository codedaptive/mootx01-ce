//! registry_table_declaration: the schema declaration of the snapshot registry table.

use super::SNAPSHOT_REGISTRY_TABLE;
use crate::schema::{ColumnDeclaration, TableDeclaration};
use crate::types::TypedValue;

/// The schema declaration of the snapshot registry table.
/// Kits include it in their SchemaDeclaration.tables array.
///
/// `physical_time`, `logical_count` and `node_id` hold the snapshot HLC at
/// full precision (NOT NULL DEFAULT 0, the audit table's B-10 columns); the
/// registry orders on them and reads its HLC from them. `hlc` is the packed
/// form: written, but never read back or ordered on.
pub fn registry_table_declaration() -> TableDeclaration {
    TableDeclaration::new(
        SNAPSHOT_REGISTRY_TABLE,
        vec![
            ColumnDeclaration::text("snapshot_id"),
            ColumnDeclaration::hlc("hlc"),
            ColumnDeclaration::int("physical_time").with_default(TypedValue::Int(0)),
            ColumnDeclaration::int("logical_count").with_default(TypedValue::Int(0)),
            ColumnDeclaration::int("node_id").with_default(TypedValue::Int(0)),
            ColumnDeclaration::text("label").nullable(),
            ColumnDeclaration::timestamp("created_at"),
        ],
        vec!["snapshot_id".to_string()],
    )
}
