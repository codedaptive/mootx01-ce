//! `dataset_column_types`: a dataset handle's column names and type labels.

use std::collections::BTreeMap;

use locus_kit::dataset_handle::DatasetHandleContent;

pub(super) fn dataset_column_types(content: &DatasetHandleContent) -> Result<BTreeMap<String, String>, String> {
    let columns: BTreeMap<String, String> = content.columns.iter().map(|column| {
        (column.name.clone(), column.data_type.clone())
    }).collect();
    (!columns.is_empty()).then_some(columns).ok_or_else(|| "dataset schema unavailable".to_owned())
}
