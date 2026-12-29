use persistence_kit::schema::{Migration, SchemaOperation, ColumnDeclaration};

pub(crate) fn hop_20_to_21() -> Migration {
    Migration { from_version: 20, to_version: 21, operations: vec![
        SchemaOperation::AddColumn { table: "kg_facts".into(), column: ColumnDeclaration::text("derivation_result_id").nullable() },
    ] }
}
