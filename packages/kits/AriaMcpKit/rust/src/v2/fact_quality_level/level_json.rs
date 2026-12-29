use serde_json::{json, Value};

use super::V2KindLevel;

pub(super) fn level_json(level: &V2KindLevel) -> Value {
    json!({"kind": level.kind, "level": level.level, "origin": level.origin})
}
