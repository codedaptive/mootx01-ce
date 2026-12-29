use persistence_kit::schema::{Migration, SchemaOperation, ColumnDeclaration};

pub(crate) fn hop_21_to_22() -> Migration {
    Migration { from_version: 21, to_version: 22, operations: vec![
        SchemaOperation::AddColumn { table: "kg_facts".into(), column: ColumnDeclaration::bitmap("template_bitmap") },
    ] }
}
