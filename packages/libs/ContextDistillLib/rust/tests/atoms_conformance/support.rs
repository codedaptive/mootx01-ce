//! Loaders for the atoms fixture pin: the pinned fixture file, and each drawer's original
//! text from the oracle beds.

use crate::oracle_vectors;

use serde_json::Value;
use std::path::PathBuf;

// ---------------------------------------------------------------------------
// Helper: load atoms-fixture-v22.json
// ---------------------------------------------------------------------------

pub(super) fn load_atoms_fixture() -> Vec<Value> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../Tests/ContextDistillLibTests/Vectors/atoms-fixture-v22.json");
    let content = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("Failed to read atoms-fixture-v22.json: {e}"));
    serde_json::from_str(&content).expect("valid JSON in atoms-fixture-v22.json")
}

// ---------------------------------------------------------------------------
// Helper: find the original text for a drawer_id across all beds
// ---------------------------------------------------------------------------

pub(super) fn find_original_for_drawer(drawer_id: &str) -> String {
    for bed in &["debug7", "sample30", "locomo", "blind200"] {
        let rows = oracle_vectors::load_bed(bed);
        for row in rows {
            if row["drawer_id"].as_str() == Some(drawer_id) {
                return row["original"].as_str().expect("original").to_string();
            }
        }
    }
    panic!("drawer_id {drawer_id} not found in any bed");
}
