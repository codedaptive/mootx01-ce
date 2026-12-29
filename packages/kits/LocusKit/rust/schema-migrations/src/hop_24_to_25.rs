use persistence_kit::schema::{Migration, SchemaOperation, ColumnDeclaration};
use persistence_kit::types::TypedValue;

pub(crate) fn hop_24_to_25() -> Migration {
    Migration {
        from_version: 24,
        to_version: 25,
        operations: vec![
            SchemaOperation::AddColumn { table: "snapshot_registry".to_string(), column: ColumnDeclaration::int("physical_time").with_default(TypedValue::Int(0)) },
            SchemaOperation::AddColumn { table: "snapshot_registry".to_string(), column: ColumnDeclaration::int("logical_count").with_default(TypedValue::Int(0)) },
            SchemaOperation::AddColumn { table: "snapshot_registry".to_string(), column: ColumnDeclaration::int("node_id").with_default(TypedValue::Int(0)) },
        ],
    }
}
