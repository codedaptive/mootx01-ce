//! `project_lens_theme_weather`: the `LensThemeWeather` lower receipt as its v2 wire data.

use serde_json::json;

use crate::v2::recall_lens::V2RecallLensResult;

use super::{json_value, required_field};

pub(super) fn project_lens_theme_weather(result: &V2RecallLensResult) -> Result<serde_json::Value, ()> {
    Ok(json!({
        "weather": result.rows.iter().map(|row| Ok(json!({
            "category": json_value(required_field(row, "category")?)?,
            "momentum": json_value(required_field(row, "momentum")?)?,
        }))).collect::<Result<Vec<_>, ()>>()?,
    }))
}
