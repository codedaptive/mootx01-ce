//! Shared setup for the dataset security pieces: the `args!` builder and the
//! typed dataset filing and stored-row readers.

use std::collections::BTreeMap;

use aria_mcp::{
    dataset_tools::{file_dataset_snapshot, DatasetFileInput},
    estate_registry::OpenEstate,
};
use serving_lib::JsonValue;
use persistence_kit::types::TypedValue;

macro_rules! args {
    ( $( $k:expr => $v:expr ),+ $(,)? ) => {{
        let mut values = BTreeMap::new();
        $( values.insert($k.to_owned(), JsonValue::try_from(serde_json::json!($v)).unwrap()); )+
        values
    }};
}
pub(super) use args;

/// Files one dataset through the typed selected lower and returns its id.
pub(super) fn file_dataset(
    open: &OpenEstate,
    name: &str,
    columns: Option<&[JsonValue]>,
    rows: Option<&[JsonValue]>,
    csv_path: Option<&str>,
) -> uuid::Uuid {
    file_dataset_snapshot(open, DatasetFileInput {
        name,
        location: "tests/dataset",
        columns,
        rows,
        csv_path,
        wing: None,
        sensitivity_raw: 0,
        now_millis: 1_788_912_000_000,
    })
    .expect("the dataset must file")
    .dataset_id
}

/// The typed rows a dataset stored, keyed by their `key` text column.
pub(super) fn stored_rows_by_key(
    open: &OpenEstate,
    dataset_id: uuid::Uuid,
) -> BTreeMap<String, BTreeMap<String, TypedValue>> {
    let storage = open.store.storage().expect("the estate has a storage layer");
    let dataset_store = storage.dataset_store().expect("the estate stores datasets");
    let rows = dataset_store
        .query_rows(dataset_id, None, &[], None, None, None)
        .expect("stored dataset rows must read");
    rows.into_iter()
        .map(|row| {
            let key = match row.values.get("key") {
                Some(TypedValue::Text(key)) => key.clone(),
                other => panic!("stored row has no text key: {other:?}"),
            };
            (key, row.values)
        })
        .collect()
}

/// One stored cell. The column must exist in the stored row: an explicit null is
/// stored as `TypedValue::Null`, so an absent column is a failure, never a silent null.
pub(super) fn cell(stored: &BTreeMap<String, BTreeMap<String, TypedValue>>, key: &str, column: &str) -> TypedValue {
    let row = stored.get(key).unwrap_or_else(|| panic!("row {key} was not stored"));
    row.get(column).cloned().unwrap_or_else(|| panic!("row {key} has no stored column {column}"))
}
