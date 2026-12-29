use persistence_kit::schema::{Migration, SchemaOperation, IndexDeclaration};
use crate::EVENT_TIME_REPAIR_SQL;

pub(crate) fn hop_22_to_23() -> Migration {
    Migration {
        from_version: 22,
        to_version: 23,
        operations: vec![
            SchemaOperation::Custom {
                sqlite: Some(EVENT_TIME_REPAIR_SQL.to_string()),
                postgresql: Some(EVENT_TIME_REPAIR_SQL.to_string()),
            },
            SchemaOperation::RebuildTable { name: "drawers".to_string() },
            SchemaOperation::AddIndex(IndexDeclaration::new(
                "idx_drawers_eventTime",
                "drawers",
                vec!["eventTime".to_string()],
            )),
        ],
    }
}
