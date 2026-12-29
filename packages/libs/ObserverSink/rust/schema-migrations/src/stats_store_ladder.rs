use observer_sink::{StatsStore, StatsStoreSchema};
use persistence_kit::{
    ColumnDeclaration, ColumnType, IndexDeclaration, Migration, SchemaDeclaration,
    SchemaOperation, TableDeclaration,
};

pub(crate) fn stats_store_ladder() -> SchemaDeclaration {
    fn col_text(name: &str) -> ColumnDeclaration {
        ColumnDeclaration {
            name: name.to_string(),
            column_type: ColumnType::Text,
            nullable: false,
            default_value: None,
            role: None,
        }
    }
    fn col_text_nullable(name: &str) -> ColumnDeclaration {
        ColumnDeclaration {
            name: name.to_string(),
            column_type: ColumnType::Text,
            nullable: true,
            default_value: None,
            role: None,
        }
    }
    fn col_timestamp(name: &str) -> ColumnDeclaration {
        ColumnDeclaration {
            name: name.to_string(),
            column_type: ColumnType::Timestamp,
            nullable: false,
            default_value: None,
            role: None,
        }
    }

    SchemaDeclaration {
        migrations: vec![
            Migration {
                from_version: 1,
                to_version: 2,
                operations: vec![
                    SchemaOperation::CreateTable(TableDeclaration {
                        name: StatsStoreSchema::TOPOLOGY_SNAPSHOTS_TABLE.to_string(),
                        columns: vec![
                            col_text(StatsStoreSchema::ESTATE_COLUMN),
                            col_timestamp(StatsStoreSchema::GENERATED_AT_COLUMN),
                            col_text(StatsStoreSchema::PAYLOAD_COLUMN),
                        ],
                        primary_key: vec![StatsStoreSchema::ESTATE_COLUMN.to_string()],
                        unique_constraints: vec![],
                        generated_columns: vec![],
                        append_only: false,
                        hashable: false,
                    }),
                ],
            },
            Migration {
                from_version: 2,
                to_version: 3,
                operations: vec![
                    SchemaOperation::AddColumn {
                        table: StatsStoreSchema::TOPOLOGY_SNAPSHOTS_TABLE.to_string(),
                        column: col_text_nullable(StatsStoreSchema::TOPOLOGY_FINGERPRINT_COLUMN),
                    },
                ],
            },
            Migration {
                from_version: 3,
                to_version: 4,
                operations: vec![
                    SchemaOperation::AddIndex(IndexDeclaration::new(
                        "idx_metric_samples_dropbox_id".to_string(),
                        StatsStoreSchema::METRIC_SAMPLES_TABLE.to_string(),
                        vec![StatsStoreSchema::DROPBOX_ID_COLUMN.to_string()],
                    )),
                ],
            },
            Migration {
                from_version: 4,
                to_version: 5,
                operations: vec![
                    SchemaOperation::DropIndex {
                        name: "idx_metric_samples_dropbox_id".to_string(),
                    },
                    SchemaOperation::AddIndex(IndexDeclaration::new(
                        "idx_metric_samples_dropbox_name_ts".to_string(),
                        StatsStoreSchema::METRIC_SAMPLES_TABLE.to_string(),
                        vec![
                            StatsStoreSchema::DROPBOX_ID_COLUMN.to_string(),
                            StatsStoreSchema::NAME_COLUMN.to_string(),
                            StatsStoreSchema::TS_COLUMN.to_string(),
                        ],
                    )),
                ],
            },
            Migration {
                from_version: 5,
                to_version: 6,
                operations: vec![SchemaOperation::AddIndex(IndexDeclaration::new(
                    "idx_metric_samples_name_ts".to_string(),
                    StatsStoreSchema::METRIC_SAMPLES_TABLE.to_string(),
                    vec![
                        StatsStoreSchema::NAME_COLUMN.to_string(),
                        StatsStoreSchema::TS_COLUMN.to_string(),
                    ],
                ))],
            },
            Migration {
                from_version: 6,
                to_version: 7,
                operations: vec![],
            },
        ],
        ..StatsStore::schema()
    }
}

#[cfg(test)]
#[path = "stats_store_ladder_tests.rs"]
mod tests;
