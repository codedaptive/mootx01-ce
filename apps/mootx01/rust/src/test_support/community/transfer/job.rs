//! `job`: a submitted result's job id.

use serde_json::Value;

use super::body::body;

pub fn job(result: &Value) -> String { body(result)["jobID"].as_str().unwrap().to_owned() }
