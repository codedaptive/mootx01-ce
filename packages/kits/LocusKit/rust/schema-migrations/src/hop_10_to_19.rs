use persistence_kit::schema::{Migration, SchemaOperation, ColumnDeclaration, IndexDeclaration};
use persistence_kit::types::TypedValue;
use crate::SUPPORTED_UPGRADE_FLOOR;
use locus_kit::schema::encoder_models_table;

pub(crate) fn hop_10_to_19() -> Migration {
    Migration {
        from_version: SUPPORTED_UPGRADE_FLOOR,
        to_version: 19,
        operations: vec![
            SchemaOperation::AddColumn {
                table: "container_fingerprints".to_string(),
                column: ColumnDeclaration::new(
                    "operationalAND",
                    persistence_kit::types::ColumnType::Bitmap,
                )
                .with_default(TypedValue::Bitmap(-1)),
            },
            SchemaOperation::AddColumn {
                table: "drawers".to_string(),
                column: ColumnDeclaration::text("subject").nullable(),
            },
            SchemaOperation::AddColumn {
                table: "drawers".to_string(),
                column: ColumnDeclaration::text("subject_pipeline_version").nullable(),
            },
            SchemaOperation::AddColumn {
                table: "drawers".to_string(),
                column: ColumnDeclaration::timestamp("subject_at").nullable(),
            },
            SchemaOperation::AddColumn {
                table: "kg_facts".to_string(),
                column: ColumnDeclaration::text("addedBy")
                    .with_default(TypedValue::Text(String::new())),
            },
            SchemaOperation::AddColumn {
                table: "kg_facts".to_string(),
                column: ColumnDeclaration::text("foreignSourceKey")
                    .with_default(TypedValue::Text(String::new())),
            },
            SchemaOperation::AddColumn {
                table: "kg_facts".to_string(),
                column: ColumnDeclaration::text("foreignRecordID")
                    .with_default(TypedValue::Text(String::new())),
            },
            SchemaOperation::AddIndex(IndexDeclaration::new(
                "idx_drawers_filedAt",
                "drawers",
                vec!["filedAt".to_string()],
            )),
            SchemaOperation::AddColumn {
                table: "recall_trace".to_string(),
                column: ColumnDeclaration::text("door").nullable(),
            },
            SchemaOperation::AddColumn {
                table: "recall_trace".to_string(),
                column: ColumnDeclaration::text("composition").nullable(),
            },
            SchemaOperation::AddColumn {
                table: "recall_trace".to_string(),
                column: ColumnDeclaration::text("laneRanks").nullable(),
            },
            SchemaOperation::CreateTable(encoder_models_table()),
            SchemaOperation::AddColumn {
                table: "drawers".to_string(),
                column: ColumnDeclaration::text("ssc_facts").nullable(),
            },
        ],
    }
}
