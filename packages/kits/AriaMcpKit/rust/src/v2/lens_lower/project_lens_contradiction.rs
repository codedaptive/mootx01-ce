//! `project_lens_contradiction`: the `LensContradiction` lower receipt as its v2 wire data.

use serde_json::json;

use serving_lib::JsonValue;
use crate::v2::recall_lens::V2RecallLensResult;

use super::{json_value, one_row, required_field};

pub(super) fn project_lens_contradiction(result: &V2RecallLensResult) -> Result<serde_json::Value, ()> {
    let row = one_row(result)?;
    let JsonValue::Array(tunnels) = required_field(row, "contradicts_tunnels")? else {
        return Err(());
    };
    let contradicts_tunnels = tunnels
        .iter()
        .map(|tunnel| {
            let JsonValue::Object(tunnel) = tunnel else {
                return Err(());
            };
            let mut output = serde_json::Map::new();
            output.insert("id".to_owned(), json_value(required_field(tunnel, "id")?)?);
            output.insert(
                "lifecycle".to_owned(),
                json_value(required_field(tunnel, "lifecycle")?)?,
            );
            for (source, target) in [
                ("source_drawer_id", "sourceDrawerId"),
                ("target_drawer_id", "targetDrawerId"),
            ] {
                if let Some(value) = tunnel.get(source) {
                    output.insert(target.to_owned(), json_value(value)?);
                }
            }
            Ok(serde_json::Value::Object(output))
        })
        .collect::<Result<Vec<_>, ()>>()?;
    Ok(json!({
        "contradictsTunnels": contradicts_tunnels,
        "conflictingFacts": json_value(required_field(row, "conflicting_facts")?)?,
        "totalContradictionCount": json_value(required_field(row, "total_contradiction_count")?)?,
        "totalConflictingFactGroupCount": json_value(required_field(row, "total_conflicting_fact_group_count")?)?,
        "withheldContradictionCount": json_value(required_field(row, "withheld_contradiction_count")?)?,
        "withheldConflictingFactGroupCount": json_value(required_field(row, "withheld_conflicting_fact_group_count")?)?,
    }))
}
