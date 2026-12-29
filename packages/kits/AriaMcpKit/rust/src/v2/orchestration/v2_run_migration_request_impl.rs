//! The strict argument decoder of `V2RunMigrationRequest`.
use serving_lib::JsonValue;
use crate::v2::codec::{optional_uuid, required_string, strict_object, V2DecodeResult, V2InvalidArgument};

use super::{V2MigrationEntry, V2MigrationPlan, V2RunMigrationRequest};

impl V2RunMigrationRequest {
    pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> {
        let object = strict_object(value, ["corpusName", "entries", "plans", "estate_id"])?;
        // Validation order: the corpus name, both arrays' shapes, then their members.
        let corpus_name = required_string(object, "corpusName")?.to_owned();
        let raw_entries = required_array(object, "entries")?;
        let raw_plans = required_array(object, "plans")?;
        // Each element's fault names its full path, `$.entries[i].key` or
        // `$.plans[i].key`.
        let entries = raw_entries.iter().enumerate()
            .map(|(index, entry)| V2MigrationEntry::decode(entry).map_err(|e| e.nested(&format!("$.entries[{index}]"))))
            .collect::<V2DecodeResult<Vec<_>>>()?;
        let plans = raw_plans.iter().enumerate()
            .map(|(index, plan)| V2MigrationPlan::decode(plan).map_err(|e| e.nested(&format!("$.plans[{index}]"))))
            .collect::<V2DecodeResult<Vec<_>>>()?;
        Ok(Self {
            corpus_name,
            entries,
            plans,
            estate_id: optional_uuid(object, "estate_id")?,
        })
    }
}

fn required_array<'a>(object: &'a std::collections::BTreeMap<String, JsonValue>, key: &str) -> V2DecodeResult<&'a Vec<JsonValue>> {
    match object.get(key) {
        Some(JsonValue::Array(values)) => Ok(values),
        // A missing and a non-array value are worded alike.
        _ => Err(V2InvalidArgument::new(format!("$.{key}"), format!("Argument '{key}' must be an array."))),
    }
}
