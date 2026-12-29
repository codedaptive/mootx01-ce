// hlc_value: an HLC as its snake_case JSON object (SPEC C-7).

use serde_json::{Map, Value};

use super::{sort_map_alpha, HLC};

pub(super) fn hlc_value(hlc: &HLC) -> Value {
    let mut m = Map::new();
    m.insert(
        "physical_time".into(),
        Value::Number(serde_json::Number::from(hlc.physical_time)),
    );
    m.insert(
        "logical_count".into(),
        Value::Number(serde_json::Number::from(hlc.logical_count as i64)),
    );
    let unsigned = hlc.node_id as u32;
    m.insert(
        "node_id".into(),
        Value::Number(serde_json::Number::from(unsigned as u64)),
    );
    sort_map_alpha(Value::Object(m))
}
