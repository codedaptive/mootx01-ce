//! `ParseResult`: the schema and typed rows of a CSV or inline-rows import.

use std::collections::BTreeMap;

use persistence_kit::dataset_store::DatasetSchema;
use persistence_kit::types::TypedValue;

/// Intermediate result from CSV or inline-rows import.
pub(super) struct ParseResult {
    pub(super) schema: DatasetSchema,
    pub(super) rows: Vec<BTreeMap<String, TypedValue>>,
}
