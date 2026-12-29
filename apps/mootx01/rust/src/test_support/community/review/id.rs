//! `id`: a JSON string value as a UUID.

use serde_json::Value;
use uuid::Uuid;

pub fn id(value: &Value) -> Uuid { Uuid::parse_str(value.as_str().unwrap()).unwrap() }
