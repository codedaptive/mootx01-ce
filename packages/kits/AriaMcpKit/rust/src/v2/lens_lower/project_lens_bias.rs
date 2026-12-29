//! `project_lens_bias`: the `LensBias` lower receipt as its v2 wire data.

use serde_json::json;

use crate::v2::recall_lens::V2RecallLensResult;

use super::{json_value, required_field, string_field};

pub(super) fn project_lens_bias(result: &V2RecallLensResult) -> Result<serde_json::Value, ()> {
    let mut biased_for = Vec::new();
    let mut biased_against = Vec::new();
    let mut dismissal = Vec::new();
    let mut learned = Vec::new();
    for row in &result.rows {
        match string_field(row, "kind")? {
            "for" => biased_for.push(json!({
                "label": json_value(required_field(row, "label")?)?,
                "bias": json_value(required_field(row, "bias")?)?,
            })),
            "against" => biased_against.push(json!({
                "label": json_value(required_field(row, "label")?)?,
                "bias": json_value(required_field(row, "bias")?)?,
            })),
            "dismissal" => dismissal.push(json!({
                "nodeId": json_value(required_field(row, "label")?)?,
                "rate": json_value(required_field(row, "rate")?)?,
            })),
            "learned" => learned.push(json!({
                "label": json_value(required_field(row, "label")?)?,
                "strength": json_value(required_field(row, "strength")?)?,
                "endorsements": json_value(required_field(row, "endorsements")?)?,
                "dismissals": json_value(required_field(row, "dismissals")?)?,
            })),
            _ => return Err(()),
        }
    }
    Ok(json!({
        "biasedFor": biased_for,
        "biasedAgainst": biased_against,
        "dismissal": dismissal,
        "learned": learned,
    }))
}
