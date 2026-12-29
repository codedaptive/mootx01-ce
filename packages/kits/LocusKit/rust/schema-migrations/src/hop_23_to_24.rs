use persistence_kit::schema::{Migration, SchemaOperation};

pub(crate) fn hop_23_to_24() -> Migration {
    Migration {
        from_version: 23,
        to_version: 24,
        operations: vec![
            SchemaOperation::DropIndex { name: "idx_drawers_span_debt".to_string() },
            SchemaOperation::DropIndex { name: "idx_kg_facts_vector_debt".to_string() },
            SchemaOperation::DropIndex { name: "idx_kg_facts_vector_holders".to_string() },
        ],
    }
}
