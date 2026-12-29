//! `file_dataset_snapshot`: create a dataset from decoded v2 input, with the `added_by` identity it records.

use std::collections::HashMap;

use uuid::Uuid;

use crate::estate_registry::OpenEstate;
use serving_lib::JsonValue;

use genius_locus_kit::dataset_signatures::DATASET_SIGNATURE_SAMPLE_SIZE;
use locus_kit::dataset_handle::DatasetColumnSummary;
use persistence_kit::validate_sql_identifier;

use super::column_type_label::column_type_label;
use super::parse_column_specs::parse_column_specs;
use super::parse_csv::parse_csv;
use super::parse_inline_rows::parse_inline_rows;
use super::resolve_csv_path::resolve_csv_path;
use super::{DatasetFileInput, DatasetFiledSnapshot};

/// Server identity recorded as `added_by` on dataset handles; matches the Swift
/// default when no server identity is set.
const DATASET_ADDED_BY: &str = "aria-mcp-server";

/// Create a dataset from already-decoded v2 input, preserving the production
/// table/handle transaction and signature behavior without v1 argument parsing.
pub fn file_dataset_snapshot(
    open: &OpenEstate,
    input: DatasetFileInput<'_>,
) -> Result<DatasetFiledSnapshot, String> {
    let columns_value = input.columns.map(|values| JsonValue::Array(values.to_vec()));
    let column_specs = parse_column_specs(columns_value.as_ref()).map_err(|error| format!("{error:?}"))?;
    if input.csv_path.is_some() && input.rows.is_some() {
        return Err("moot_file_dataset: supply either rows or csv_path, not both".to_owned());
    }
    for spec in &column_specs {
        validate_sql_identifier(&spec.name).map_err(|error| format!(
            "moot_file_dataset: invalid column identifier \"{}\": {error}", spec.name
        ))?;
    }

    let (parse_result, source_description) = match (input.csv_path, input.rows) {
        (Some(path), None) => {
            let resolved = resolve_csv_path(path)?;
            let parsed = parse_csv(&resolved, &column_specs)?;
            let basename = std::path::Path::new(&resolved).file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or(resolved);
            (parsed, format!("csv:{basename}"))
        }
        (None, Some(rows)) => {
            if column_specs.is_empty() {
                return Err("moot_file_dataset: columns is required when using inline rows".to_owned());
            }
            let rows_value = JsonValue::Array(rows.to_vec());
            (parse_inline_rows(&rows_value, &column_specs)?, format!("inline_rows:{}", input.name))
        }
        (None, None) => return Err("moot_file_dataset: either rows or csv_path is required".to_owned()),
        (Some(_), Some(_)) => unreachable!("checked above"),
    };
    let schema = parse_result.schema;
    let typed_rows = parse_result.rows;
    let dataset_id = Uuid::new_v4();
    let column_summaries: Vec<DatasetColumnSummary> = schema.columns.iter().map(|column| {
        DatasetColumnSummary { name: column.name.clone(), data_type: column_type_label(column.column_type) }
    }).collect();
    let coord = open.coord.lock().map_err(|_| "moot_file_dataset: estate coordinator lock poisoned".to_owned())?;
    let drawer = coord.file_dataset(
        &open.handle,
        dataset_id,
        &schema,
        &typed_rows,
        column_summaries.clone(),
        &source_description,
        input.wing,
        input.location,
        DATASET_ADDED_BY,
        input.sensitivity_raw,
        "000",
        input.now_millis,
    ).map_err(|error| format!("moot_file_dataset: {error:?}"))?;
    let storage = open.store.storage().ok_or_else(|| {
        "moot_file_dataset: estate storage does not support datasets (no storage layer)".to_owned()
    })?;
    let dataset_store = storage.dataset_store().map_err(|error| format!(
        "moot_file_dataset: estate storage does not support datasets: {error}"
    ))?;
    let mut signatures = "computed".to_owned();
    let signature_result: Result<(), String> = (|| {
        let sampled_rows = dataset_store.query_rows(
            dataset_id, None, &[], Some(DATASET_SIGNATURE_SAMPLE_SIZE), None, None,
        ).map_err(|error| error.to_string())?;
        let mut stats = HashMap::new();
        for column in &schema.columns {
            stats.insert(column.name.clone(), dataset_store.column_stats(dataset_id, &column.name)
                .map_err(|error| error.to_string())?);
        }
        coord.compute_dataset_signatures_at(
            &open.handle, &drawer.id, &column_summaries, &stats, &sampled_rows, input.now_millis,
        ).map_err(|error| format!("{error:?}"))?;
        Ok(())
    })();
    if let Err(error) = signature_result {
        signatures = format!("pending ({error})");
    }
    Ok(DatasetFiledSnapshot {
        dataset_id,
        handle_memory_id: drawer.id,
        name: input.name.to_owned(),
        location: input.location.to_owned(),
        wing: input.wing.map(ToOwned::to_owned),
        columns: schema.columns.len(),
        rows: typed_rows.len(),
        source: source_description,
        sensitivity: format!("{:?}", locus_kit::adjectives::AdjectiveSensitivity::from_raw(input.sensitivity_raw)).to_lowercase(),
        signatures,
    })
}
