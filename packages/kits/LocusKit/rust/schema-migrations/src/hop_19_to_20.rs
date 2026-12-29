use persistence_kit::schema::{Migration, SchemaOperation, ColumnDeclaration};
use persistence_kit::types::TypedValue;
use locus_kit::schema::fact_extractor_models_table;

pub(crate) fn hop_19_to_20() -> Migration {
    Migration {
        from_version: 19,
        to_version: 20,
        operations: vec![
            SchemaOperation::AddColumn { table: "kg_facts".into(), column: ColumnDeclaration::text("evidenceQuote").with_default(TypedValue::Text(String::new())) },
            SchemaOperation::AddColumn { table: "kg_facts".into(), column: ColumnDeclaration::int("evidenceStart").with_default(TypedValue::Int(-1)) },
            SchemaOperation::AddColumn { table: "kg_facts".into(), column: ColumnDeclaration::int("evidenceEnd").with_default(TypedValue::Int(-1)) },
            SchemaOperation::AddColumn { table: "kg_facts".into(), column: ColumnDeclaration::int("evidenceStartUTF8Byte").with_default(TypedValue::Int(-1)) },
            SchemaOperation::AddColumn { table: "kg_facts".into(), column: ColumnDeclaration::int("evidenceEndUTF8Byte").with_default(TypedValue::Int(-1)) },
            SchemaOperation::AddColumn { table: "kg_facts".into(), column: ColumnDeclaration::text("sourceDigest").with_default(TypedValue::Text(String::new())) },
            SchemaOperation::AddColumn { table: "kg_facts".into(), column: ColumnDeclaration::text("extractorProviderID").with_default(TypedValue::Text(String::new())) },
            SchemaOperation::AddColumn { table: "kg_facts".into(), column: ColumnDeclaration::text("extractorModelID").with_default(TypedValue::Text(String::new())) },
            SchemaOperation::AddColumn { table: "kg_facts".into(), column: ColumnDeclaration::text("extractorModelVersion").with_default(TypedValue::Text(String::new())) },
            SchemaOperation::AddColumn { table: "kg_facts".into(), column: ColumnDeclaration::text("extractionSchemaVersion").with_default(TypedValue::Text(String::new())) },
            SchemaOperation::AddColumn { table: "kg_facts".into(), column: ColumnDeclaration::text("searchProjection").with_default(TypedValue::Text(String::new())) },
            SchemaOperation::AddColumn { table: "kg_facts".into(), column: ColumnDeclaration::text("searchProjectionVersion").with_default(TypedValue::Text(String::new())) },
            SchemaOperation::CreateTable(fact_extractor_models_table()),
        ],
    }
}
