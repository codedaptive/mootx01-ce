//! `summary_or_unknown`: the summary of an estate that did not open.

use serde_json::Value;

use super::summary::summary;
use crate::community::estate_lifecycle::lifecycle_constants::SCHEMA_VERSION;
use crate::community::estate_lifecycle::EstateMetadata;

/// A summary for an estate that did not open: the metadata's name and
/// schema label, or `Unknown` and the Community default.
pub(crate) fn summary_or_unknown(id: &str, metadata: Option<EstateMetadata>) -> Value {
    match metadata {
        Some(metadata) => summary(id, &metadata.name, &metadata.schema_version),
        None => summary(id, "Unknown", SCHEMA_VERSION),
    }
}

#[cfg(test)] #[path = "summary_or_unknown_tests.rs"] mod tests;
