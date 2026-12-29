//! `DatasetColumnStatsSnapshot`: one column's aggregates.

use serving_lib::JsonValue;

#[derive(Debug, Clone, PartialEq)]
pub struct DatasetColumnStatsSnapshot {
    pub count: i64,
    pub distinct_count: i64,
    pub null_count: i64,
    pub min: JsonValue,
    pub max: JsonValue,
}
