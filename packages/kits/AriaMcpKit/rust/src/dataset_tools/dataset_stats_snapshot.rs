//! `dataset_stats_snapshot`: per-column aggregates of one active dataset.

use std::collections::BTreeMap;

use uuid::Uuid;

use crate::estate_registry::OpenEstate;

use persistence_kit::validate_sql_identifier;

use super::active_dataset_handle::active_dataset_handle;
use super::dataset_column_types::dataset_column_types;
use super::typed_value_to_json::typed_value_to_json;
use super::{DatasetColumnStatsSnapshot, DatasetStatsSnapshot};

/// Return per-column aggregates for an active dataset through the same typed
/// selected-estate seam as the v2 query operation.
pub fn dataset_stats_snapshot(
    open: &OpenEstate,
    dataset_id: Uuid,
    requested_column: Option<&str>,
) -> Result<DatasetStatsSnapshot, String> {
    let (handle_drawer, handle_content) = active_dataset_handle(open, dataset_id)?;
    let schema = dataset_column_types(&handle_content)?;
    let columns = match requested_column {
        Some(column) => {
            validate_sql_identifier(column).map_err(|_| "invalid dataset column".to_owned())?;
            if !schema.contains_key(column) { return Err("unknown dataset column".to_owned()); }
            vec![column.to_owned()]
        }
        None => schema.keys().cloned().collect(),
    };
    let storage = open.store.storage().ok_or_else(|| "dataset storage unavailable".to_owned())?;
    let dataset_store = storage.dataset_store().map_err(|_| "dataset storage unavailable".to_owned())?;
    let mut stats = BTreeMap::new();
    for column in columns {
        let value = dataset_store.column_stats(dataset_id, &column)
            .map_err(|_| "dataset stats unavailable".to_owned())?;
        stats.insert(column, DatasetColumnStatsSnapshot {
            count: value.count,
            distinct_count: value.distinct_count,
            null_count: value.null_count,
            min: typed_value_to_json(&value.min),
            max: typed_value_to_json(&value.max),
        });
    }
    Ok(DatasetStatsSnapshot { dataset_id, handle_memory_id: handle_drawer.id, stats })
}
