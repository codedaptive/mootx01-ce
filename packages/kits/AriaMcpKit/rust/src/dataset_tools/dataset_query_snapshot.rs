//! `dataset_query_snapshot`: query one active dataset through the strict v2 predicate grammar.

use std::collections::BTreeMap;

use uuid::Uuid;

use crate::estate_registry::OpenEstate;
use serving_lib::JsonValue;

use persistence_kit::dataset_store::dataset_table_name;

use super::active_dataset_handle::active_dataset_handle;
use super::dataset_column_types::dataset_column_types;
use super::strict_v2_columns::strict_v2_columns;
use super::strict_v2_order_by::strict_v2_order_by;
use super::strict_v2_predicate::strict_v2_predicate;
use super::typed_value_to_json::typed_value_to_json;
use super::DatasetQuerySnapshot;

/// Query one active dataset through the strict v2 predicate grammar. Every
/// handle, schema, storage, or query failure is one opaque lower failure so
/// selected-surface callers cannot use this path as an existence oracle.
pub fn dataset_query_snapshot(
    open: &OpenEstate,
    dataset_id: Uuid,
    where_clause: Option<&BTreeMap<String, JsonValue>>,
    order_by: Option<&[JsonValue]>,
    limit: Option<usize>,
    columns: Option<&[JsonValue]>,
) -> Result<DatasetQuerySnapshot, String> {
    let (handle_drawer, handle_content) = active_dataset_handle(open, dataset_id)?;
    let table_name = dataset_table_name(dataset_id);
    let schema = dataset_column_types(&handle_content)?;
    let mut nodes = 0usize;
    let predicate = where_clause.map(|value| {
        strict_v2_predicate(value, &table_name, &schema, 1, &mut nodes)
    }).transpose()?;
    let order_by = strict_v2_order_by(order_by, &table_name, &schema)?;
    let limit = limit.unwrap_or(100);
    if !(1..=1000).contains(&limit) {
        return Err("moot_dataset_query: limit must be within 1...1000".to_owned());
    }
    let projected_columns = strict_v2_columns(columns, &schema)?;
    let storage = open.store.storage().ok_or_else(|| "dataset storage unavailable".to_owned())?;
    let dataset_store = storage.dataset_store().map_err(|_| "dataset storage unavailable".to_owned())?;
    let rows = dataset_store.query_rows(
        dataset_id, predicate.as_ref(), &order_by, Some(limit), None, projected_columns.as_deref(),
    ).map_err(|_| "dataset query unavailable".to_owned())?;
    let rows = rows.into_iter().map(|row| row.values.into_iter().map(|(column, value)| {
        (column, typed_value_to_json(&value))
    }).collect()).collect::<Vec<BTreeMap<_, _>>>();
    let state = format!("{:?}", handle_drawer.state()).to_lowercase();
    let sensitivity = format!("{:?}", handle_drawer.adjective_sensitivity()).to_lowercase();
    Ok(DatasetQuerySnapshot {
        dataset_id,
        handle_memory_id: handle_drawer.id,
        state,
        sensitivity,
        rows_returned: rows.len(),
        limit,
        rows,
        columns: Some(handle_content.columns.into_iter().map(|column| column.name).collect()),
        handle_row_count: Some(handle_content.row_count),
    })
}
