//! `token`: a plan result's plan token.

use serde_json::Value;

use super::body::body;

pub fn token(result: &Value) -> String { body(result)["plan"]["planToken"].as_str().unwrap().to_owned() }
