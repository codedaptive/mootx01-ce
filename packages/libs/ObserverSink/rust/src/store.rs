mod admission;
mod admission_gate;
mod decode_tags_json;
mod dropbox_metric_aggregate;
mod encode_tags_json;
mod epoch_to_iso8601;
mod event_row;
mod event_row_impl;
mod iso8601_to_epoch;
mod make_schema;
mod metric_row;
mod metric_row_impl;
mod retention_ceiling_second_floor;
mod stats_store_constants;
mod stats_store_control;
mod stats_store_latest_metrics;
mod stats_store_lifecycle;
mod stats_store_metric_aggregates;
mod stats_store_monitoring;
mod stats_store_new;
mod stats_store_queries;
mod stats_store_query_metrics_by_names;
mod stats_store_refusal;
mod stats_store_retention;
mod stats_store_schema;
mod stats_store_schema_declaration;
mod stats_store_schema_impl;
mod stats_store_seed_control;
mod stats_store_storage_stats;
mod stats_store_topology_read;
mod stats_store_topology_write;
mod stats_store_writes;

pub use dropbox_metric_aggregate::DropboxMetricAggregate;
pub use event_row::EventRow;
pub use metric_row::MetricRow;
pub use stats_store_schema::StatsStoreSchema;

use std::sync::Arc;

use persistence_kit::SqliteStorage;

use admission_gate::AdmissionGate;

/// Manages the SQLite stats store.
pub struct StatsStore {
    storage: Arc<SqliteStorage>,
    gate: AdmissionGate,
    #[cfg(any(test, feature = "test-seams"))]
    seed_hook: Option<Box<dyn Fn(&str) + Send + Sync>>,
}
