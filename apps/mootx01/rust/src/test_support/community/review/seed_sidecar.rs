//! `seed_sidecar`: writes `sessions` as the fixture's review-state.json.

use serde_json::{json, Value};
use std::fs;

use super::fixture::Fixture;

pub fn seed_sidecar(f: &Fixture, sessions: Value) {
    fs::write(f._dir.join("review-state.json"), serde_json::to_vec(&json!({"sessions": sessions})).unwrap()).unwrap();
}
