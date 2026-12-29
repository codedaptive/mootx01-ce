//! Decoders that turn fixture JSON into the composer's control-signal and
//! S6 cell types, for `verify_case`.

use aria_mcp::result_composer::{ControlSignals, TabularCellValue, TemporalCapability};

// ─── decoding helpers ─────────────────────────────────────────────────────────

/// Decode a ControlSignals from a fixture control JSON object.
pub(super) fn decode_control_signals(json: &serde_json::Value) -> ControlSignals {
    let temporal_capability = if json["temporalCapability"].is_object() {
        let tc = &json["temporalCapability"];
        Some(TemporalCapability {
            mode: tc["mode"].as_str().unwrap_or("").to_string(),
            source: tc["source"].as_str().unwrap_or("").to_string(),
            grab: tc["grab"].as_str().unwrap_or("").to_string(),
            from: tc["from"].as_str().unwrap_or("").to_string(),
            to: tc["to"].as_str().unwrap_or("").to_string(),
            widened_days: tc["widenedDays"].as_i64(),
        })
    } else {
        None
    };

    ControlSignals {
        discrimination: json["discrimination"].as_str().map(|s| s.to_string()),
        temporal_narration: json["temporalNarration"].as_str().map(|s| s.to_string()),
        temporal_capability,
        walk_stage: json["walkStage"].as_str().map(|s| s.to_string()),
        walk_stopped_early: if json["walkStoppedEarly"].is_null() {
            None
        } else {
            json["walkStoppedEarly"].as_bool()
        },
        degraded_stages: json["degradedStages"].as_array()
            .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
            .unwrap_or_default(),
        tie_note: json["tieNote"].as_bool().unwrap_or(false),
        hint: json["hint"].as_str().map(|s| s.to_string()),
    }
}

/// Decode a S6 cell value from a JSON value.
/// null → None; integer → Integer; float → Float; bool → Bool; string → Text.
pub(super) fn decode_s6_cell(v: &serde_json::Value) -> Option<TabularCellValue> {
    match v {
        serde_json::Value::Null => None,
        serde_json::Value::Bool(b) => Some(TabularCellValue::Bool(*b)),
        serde_json::Value::Number(n) => {
            // Prefer integer if the number is an exact integer.
            if let Some(i) = n.as_i64() {
                // Distinguish integer vs float: if the JSON number has a decimal
                // component (i.e. as_f64 ≠ i as f64, or the original JSON text
                // has a '.'), use Float. Otherwise Integer.
                let as_f = n.as_f64().unwrap_or(0.0);
                if (i as f64) == as_f && !format!("{}", v).contains('.') {
                    Some(TabularCellValue::Integer(i))
                } else {
                    Some(TabularCellValue::Float(as_f))
                }
            } else if let Some(f) = n.as_f64() {
                Some(TabularCellValue::Float(f))
            } else {
                None
            }
        }
        serde_json::Value::String(s) => Some(TabularCellValue::Text(s.clone())),
        _ => None,
    }
}
