use serde::{Deserialize, Serialize};

/// Schema summary for one column in a dataset handle.
///
/// Stored inside `DatasetHandleContent.columns`. The `dataType` string
/// matches the backend DDL type supplied at `DatasetStore::create_dataset`
/// time (e.g. "TEXT", "INTEGER", "REAL"). Case and whitespace are
/// preserved verbatim; no normalisation is applied by the handle layer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DatasetColumnSummary {
    /// Column name. Validated via `validate_dataset_column_identifier` at
    /// dataset creation time; this value is already clean when stored here.
    pub name: String,

    /// Backend DDL type string (e.g. "TEXT", "INTEGER", "REAL"). Case and
    /// whitespace are preserved verbatim from the schema declaration.
    pub data_type: String,
}
