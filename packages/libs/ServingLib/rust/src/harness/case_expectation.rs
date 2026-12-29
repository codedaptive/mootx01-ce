use serde_json::{Map, Value};

use crate::FrameReply;

const EXPECT_KEYS: [&str; 4] = ["body", "bodyBytes", "fields", "status"];

pub(super) struct CaseExpectation {
    status: Option<u64>,
    body: Option<Value>,
    body_bytes: Option<String>,
    fields: Vec<(String, Value)>,
}

impl CaseExpectation {
    pub(super) fn parse(name: &str, expect: &Map<String, Value>) -> Result<Self, String> {
        if let Some(key) = expect.keys().filter(|key| !EXPECT_KEYS.contains(&key.as_str())).min() {
            return Err(format!("case {name} has unknown expect key {key}"));
        }
        let status = match expect.get("status") {
            None => None,
            Some(status) => Some(http_status(status).ok_or(format!("case {name} status is not an HTTP status"))?),
        };
        let body_bytes = match expect.get("bodyBytes") {
            None => None,
            Some(text) => Some(text.as_str().ok_or(format!("case {name} bodyBytes is not a string"))?.to_string()),
        };
        let mut fields: Vec<(String, Value)> = match expect.get("fields") {
            None => Vec::new(),
            Some(fields) => fields
                .as_object()
                .ok_or(format!("case {name} fields is not an object"))?
                .iter()
                .map(|(path, value)| (path.clone(), value.clone()))
                .collect(),
        };
        fields.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(CaseExpectation { status, body: expect.get("body").cloned(), body_bytes, fields })
    }

    pub(super) fn difference(&self, reply: &FrameReply) -> Option<String> {
        if let Some(want) = self.status {
            if reply.status.map(u64::from) != Some(want) {
                let got = reply.status.map_or("no HTTP status".to_string(), |status| status.to_string());
                return Some(format!("status: expected {want}, got {got}"));
            }
        }
        if let Some(want) = &self.body_bytes {
            if reply.body != want.as_bytes() {
                let got = String::from_utf8_lossy(&reply.body);
                return Some(format!("bodyBytes: expected {want:?}, got {got:?}"));
            }
        }
        if self.body.is_none() && self.fields.is_empty() {
            return None;
        }
        let parsed = match serde_json::from_slice::<Value>(&reply.body) {
            Ok(parsed) => parsed,
            Err(error) => return Some(format!("reply is not JSON: {error}")),
        };
        if let Some(want) = self.body.as_ref().filter(|want| **want != parsed) {
            return Some(format!("body: expected {want}, got {parsed}"));
        }
        self.fields.iter().find_map(|(path, want)| match value_at(&parsed, path) {
            None => Some(format!("field {path}: missing")),
            Some(got) if got != want => Some(format!("field {path}: expected {want}, got {got}")),
            Some(_) => None,
        })
    }
}

fn http_status(status: &Value) -> Option<u64> {
    let value = status.as_u64().or_else(|| {
        status.as_f64().filter(|float| (100.0..=599.0).contains(float) && float.fract() == 0.0).map(|float| float as u64)
    })?;
    (100..=599).contains(&value).then_some(value)
}

fn value_at<'a>(root: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('.').try_fold(root, |current, segment| match current {
        Value::Object(object) => object.get(segment),
        Value::Array(array) => {
            segment.parse::<i64>().ok().and_then(|index| usize::try_from(index).ok()).and_then(|index| array.get(index))
        }
        _ => None,
    })
}
