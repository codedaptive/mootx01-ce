use genius_locus_kit::estate_format::EstateFormatVersion;
use serde_json::{json, Map, Value};

use super::object::object;
use super::summary::summary;

pub(crate) fn migration_required(
    plan_id: &str,
    estate_id: &str,
    estate_name: &str,
    found: Option<EstateFormatVersion>,
) -> Map<String, Value> {
    let source = found.map_or_else(|| "none".to_string(), |version| version.to_string());
    object(json!({
        "state": "migrationRequired",
        "plan": {
            "id": plan_id,
            "estate": summary(estate_id, estate_name, &source),
            "sourceVersion": source,
            "targetVersion": EstateFormatVersion::CURRENT.to_string(),
            "expectedEffect": "Run mootx01 upgrade with the estate stopped; it brings the estate to this build's format.",
        },
    }))
}

#[cfg(test)] #[path = "migration_required_tests.rs"] mod tests;
