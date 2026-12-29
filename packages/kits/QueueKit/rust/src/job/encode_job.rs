// encode_job: a job's wire JSON, keys sorted (SPEC C-7).

use serde_json::{Map, Value};

use super::{base64url_encode, hlc_value, sort_map_alpha, Job};

pub fn encode_job(job: &Job) -> Vec<u8> {
    let mut m = Map::new();
    m.insert("id".into(), Value::String(job.id.0.clone()));
    m.insert("stream_id".into(), Value::String(job.stream_id.0.clone()));
    m.insert("submitted_at".into(), hlc_value(&job.submitted_at));
    m.insert("priority".into(),
        Value::Number(serde_json::Number::from(job.priority)));
    m.insert("payload".into(), Value::String(base64url_encode(&job.payload)));
    m.insert("extensions".into(),
        sort_map_alpha(Value::Object(job.extensions.clone())));
    let sorted = sort_map_alpha(Value::Object(m));
    serde_json::to_vec(&sorted).expect("encode")
}
