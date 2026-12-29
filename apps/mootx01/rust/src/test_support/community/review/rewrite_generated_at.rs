//! `rewrite_generated_at`: sets every stored session's `generatedAt` in the
//! fixture's review-state.json.

use serde_json::{json, Value};
use std::fs;

use super::fixture::Fixture;

pub fn rewrite_generated_at(f: &Fixture, generated_at: &str) {
    let path = f._dir.join("review-state.json");
    let mut state: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    for session in state["sessions"].as_object_mut().unwrap().values_mut() {
        session["generatedAt"] = json!(generated_at);
    }
    fs::write(&path, serde_json::to_vec(&state).unwrap()).unwrap();
}
