//! `record`: one valid MOOT JSON seed record with id `id`.

use serde_json::{json, Value};

pub fn record(id: &str) -> Value {
    json!({"id":id,"content":"Valid content","event_time":"2026-01-01T00:00:00Z","room":"inbox","kind":"prose","sensitivity":"normal","exportability":"private"})
}
