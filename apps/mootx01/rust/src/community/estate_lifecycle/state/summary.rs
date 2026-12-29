//! `summary`: an `EstateSummary` (id, name, schema label).

use serde_json::{json, Value};

pub(crate) fn summary(id: &str, name: &str, schema_version: &str) -> Value {
    json!({"id": id, "name": name, "schemaVersion": schema_version})
}

#[cfg(test)] #[path = "summary_tests.rs"] mod tests;
