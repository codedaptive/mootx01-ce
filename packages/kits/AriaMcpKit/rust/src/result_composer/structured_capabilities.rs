//! `structured_capabilities`: the structuredContent capabilities object.

use super::ControlSignals;
use serde_json::{json, Value};

/// Build the capabilities object from ControlSignals.
/// Each key is ABSENT when its control line does not render.
pub fn structured_capabilities(signals: &ControlSignals) -> Option<Value> {
    let mut caps = serde_json::Map::new();

    if let Some(disc) = &signals.discrimination {
        if disc == "low" || disc == "medium" {
            caps.insert("discrimination".to_string(), json!(disc));
        }
    }

    if let Some(tc) = &signals.temporal_capability {
        let mut temporal = serde_json::Map::new();
        temporal.insert("mode".to_string(), json!(tc.mode));
        temporal.insert("source".to_string(), json!(tc.source));
        temporal.insert("grab".to_string(), json!(tc.grab));
        temporal.insert("from".to_string(), json!(tc.from));
        temporal.insert("to".to_string(), json!(tc.to));
        if let Some(wd) = tc.widened_days {
            temporal.insert("widenedDays".to_string(), json!(wd));
        }
        caps.insert("temporal".to_string(), Value::Object(temporal));
    }

    if let Some(stage) = &signals.walk_stage {
        caps.insert("walk".to_string(), json!({
            "stage": stage,
            "stoppedEarly": signals.walk_stopped_early.unwrap_or(false),
        }));
    }

    if !signals.degraded_stages.is_empty() {
        caps.insert("degraded".to_string(), json!(signals.degraded_stages));
    }

    if caps.is_empty() { None } else { Some(Value::Object(caps)) }
}
