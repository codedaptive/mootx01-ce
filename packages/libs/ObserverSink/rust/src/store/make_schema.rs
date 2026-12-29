use persistence_kit::{ColumnDeclaration, ColumnType, IndexDeclaration, SchemaDeclaration, TableDeclaration};

use super::{StatsStore, StatsStoreSchema};

pub(super) fn make_schema() -> SchemaDeclaration {
    fn column(name: &str, column_type: ColumnType, nullable: bool) -> ColumnDeclaration {
        ColumnDeclaration {
            name: name.to_string(),
            column_type,
            nullable,
            default_value: None,
            role: None,
        }
    }
    let col_uuid = |name| column(name, ColumnType::Uuid, false);
    let col_text = |name| column(name, ColumnType::Text, false);
    let col_text_nullable = |name| column(name, ColumnType::Text, true);
    let col_float = |name| column(name, ColumnType::Float, false);
    let col_int = |name| column(name, ColumnType::Int, false);
    let col_timestamp = |name| column(name, ColumnType::Timestamp, false);

    SchemaDeclaration {
        kit_id: "ObserverSink".to_string(),
        version: StatsStore::SCHEMA_VERSION,
        tables: vec![
            TableDeclaration {
                name: StatsStoreSchema::METRIC_SAMPLES_TABLE.to_string(),
                columns: vec![
                    col_uuid("row_id"),
                    col_text(StatsStoreSchema::NAME_COLUMN),
                    col_float(StatsStoreSchema::VALUE_COLUMN),
                    col_text(StatsStoreSchema::TAGS_COLUMN),
                    col_timestamp(StatsStoreSchema::TS_COLUMN),
                    col_text(StatsStoreSchema::DROPBOX_ID_COLUMN),
                ],
                primary_key: vec!["row_id".to_string()],
                unique_constraints: vec![],
                generated_columns: vec![],
                append_only: false,
                hashable: false,
            },

            TableDeclaration {
                name: StatsStoreSchema::EVENT_SAMPLES_TABLE.to_string(),
                columns: vec![
                    col_uuid("row_id"),
                    col_text(StatsStoreSchema::KIND_COLUMN),
                    col_int(StatsStoreSchema::NOUN_TYPE_COLUMN),
                    col_text(StatsStoreSchema::ROW_ID_COLUMN),
                    col_text(StatsStoreSchema::ESTATE_COLUMN),
                    col_timestamp(StatsStoreSchema::TS_COLUMN),
                    col_text(StatsStoreSchema::DROPBOX_ID_COLUMN),
                ],
                primary_key: vec!["row_id".to_string()],
                unique_constraints: vec![],
                generated_columns: vec![],
                append_only: false,
                hashable: false,
            },

            TableDeclaration {
                name: StatsStoreSchema::CONTROL_TABLE.to_string(),
                columns: vec![
                    col_text(StatsStoreSchema::KEY_COLUMN),
                    col_text(StatsStoreSchema::CONTROL_VALUE_COLUMN),
                ],
                primary_key: vec![StatsStoreSchema::KEY_COLUMN.to_string()],
                unique_constraints: vec![],
                generated_columns: vec![],
                append_only: false,
                hashable: false,
            },

            TableDeclaration {
                name: StatsStoreSchema::TOPOLOGY_SNAPSHOTS_TABLE.to_string(),
                columns: vec![
                    col_text(StatsStoreSchema::ESTATE_COLUMN),
                    col_timestamp(StatsStoreSchema::GENERATED_AT_COLUMN),
                    col_text(StatsStoreSchema::PAYLOAD_COLUMN),
                    col_text_nullable(StatsStoreSchema::TOPOLOGY_FINGERPRINT_COLUMN),
                ],
                primary_key: vec![StatsStoreSchema::ESTATE_COLUMN.to_string()],
                unique_constraints: vec![],
                generated_columns: vec![],
                append_only: false,
                hashable: false,
            },
        ],
        indices: vec![
            IndexDeclaration::new(
                "idx_metric_samples_ts".to_string(),
                StatsStoreSchema::METRIC_SAMPLES_TABLE.to_string(),
                vec![StatsStoreSchema::TS_COLUMN.to_string()],
            ),
            IndexDeclaration::new(
                "idx_event_samples_ts".to_string(),
                StatsStoreSchema::EVENT_SAMPLES_TABLE.to_string(),
                vec![StatsStoreSchema::TS_COLUMN.to_string()],
            ),
            IndexDeclaration::new(
                "idx_metric_samples_dropbox_name_ts".to_string(),
                StatsStoreSchema::METRIC_SAMPLES_TABLE.to_string(),
                vec![
                    StatsStoreSchema::DROPBOX_ID_COLUMN.to_string(),
                    StatsStoreSchema::NAME_COLUMN.to_string(),
                    StatsStoreSchema::TS_COLUMN.to_string(),
                ],
            ),
            IndexDeclaration::new(
                "idx_metric_samples_name_ts".to_string(),
                StatsStoreSchema::METRIC_SAMPLES_TABLE.to_string(),
                vec![
                    StatsStoreSchema::NAME_COLUMN.to_string(),
                    StatsStoreSchema::TS_COLUMN.to_string(),
                ],
            ),
        ],
        migrations: vec![],
    }
}
