//! Direct typed dataset snapshots for the selected v2 data-mobility lower.
//!
//! The file/query/stats seams own CSV path admission, inline parsing,
//! strict v2 predicates and type labels.
//! JSON cells retain numeric floats, lowercase UUIDs, whole-second UTC times
//! and type-only opaque markers; CSV/S6 presentation is handled separately.
//!
//! One item per file under `dataset_tools/`; this file declares them and
//! re-exports the public ones at their `crate::dataset_tools::` paths.

mod active_dataset_handle;
mod column_spec;
mod column_type_label;
mod dataset_column_stats_snapshot;
mod dataset_column_types;
mod dataset_file_input;
mod dataset_filed_snapshot;
mod dataset_query_snapshot;
mod dataset_query_snapshot_struct;
mod dataset_stats_snapshot;
mod dataset_stats_snapshot_struct;
mod file_dataset_snapshot;
mod infer_column_type;
mod json_value_to_typed;
mod parse_column_specs;
mod parse_csv;
mod parse_csv_record;
mod parse_inline_rows;
mod parse_result;
mod parse_typed_value;
mod resolve_csv_path;
mod strict_v2_columns;
mod strict_v2_order_by;
mod strict_v2_predicate;
mod typed_value_to_json;

pub use dataset_column_stats_snapshot::DatasetColumnStatsSnapshot;
pub use dataset_file_input::DatasetFileInput;
pub use dataset_filed_snapshot::DatasetFiledSnapshot;
pub use dataset_query_snapshot::dataset_query_snapshot;
pub use dataset_query_snapshot_struct::DatasetQuerySnapshot;
pub use dataset_stats_snapshot::dataset_stats_snapshot;
pub use dataset_stats_snapshot_struct::DatasetStatsSnapshot;
pub use file_dataset_snapshot::file_dataset_snapshot;
pub(crate) use json_value_to_typed::json_value_to_typed;
