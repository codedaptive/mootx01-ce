// encode_signal: a signal file's wire JSON, keys sorted (SPEC C-7).

use serde_json::{Map, Value};

use super::{hlc_value, sort_map_alpha, SignalFile};

pub fn encode_signal(sig: &SignalFile) -> Vec<u8> {
    let mut m = Map::new();
    m.insert("job_id".into(), Value::String(sig.job_id.0.clone()));
    m.insert("status".into(), Value::String(sig.status.raw().to_string()));
    let arts: Vec<Value> = sig.artifacts.iter().map(|a| {
        let mut am = Map::new();
        am.insert("type".into(), Value::String(a.type_tag().to_string()));
        am.insert("value".into(), Value::String(a.value().to_string()));
        Value::Object(am)
    }).collect();
    m.insert("artifacts".into(), Value::Array(arts));
    m.insert("completed_at".into(), hlc_value(&sig.completed_at));
    let sorted = sort_map_alpha(Value::Object(m));
    serde_json::to_vec(&sorted).expect("encode")
}
