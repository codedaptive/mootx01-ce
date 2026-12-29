//! The LP-0 runner's file reader, vector path resolver and JSON field helpers.

use serde_json::Value;
use std::path::PathBuf;
use super::run_case::run_case;

// ---------------------------------------------------------------------------
// Runner
// ---------------------------------------------------------------------------

/// Run all cases in the given vector file.
pub(super) fn run_vector_file(file_name: &str) {
    let path = vectors_path(file_name);
    let json_text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read vector file {:?}: {}", path, e));
    let root: Value = serde_json::from_str(&json_text)
        .unwrap_or_else(|e| panic!("JSON parse error in {:?}: {}", path, e));

    let cases = root["cases"]
        .as_array()
        .unwrap_or_else(|| panic!("no 'cases' array in {:?}", path));

    for case in cases {
        let case_id = case["id"].as_str().unwrap_or("?");
        let description = case["description"].as_str().unwrap_or("");
        run_case(
            case_id,
            description,
            &case["inputs"]["ops"],
            &case["expected_output"]["observations"],
        );
    }
}

// ---------------------------------------------------------------------------
// Path resolver
// ---------------------------------------------------------------------------

/// Resolve the canonical path to the LP-0 vector files.
///
/// The crate manifest is at `packages/kits/LocusKit/rust/Cargo.toml`. Walking
/// up four levels from `CARGO_MANIFEST_DIR` lands at the repo root; from there
/// the path is
/// `docs/validation/substrate_math_performance/test-harness/vectors/locuskit/`.
fn vectors_path(file_name: &str) -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    // manifest_dir = <repo>/packages/kits/LocusKit/rust
    // ../ = LocusKit  ../../ = kits  ../../../ = packages  ../../../../ = <repo>
    let repo_root = manifest_dir
        .parent() // LocusKit
        .and_then(|p| p.parent()) // kits
        .and_then(|p| p.parent()) // packages
        .and_then(|p| p.parent()) // repo root
        .expect("cannot resolve repo root from CARGO_MANIFEST_DIR");
    repo_root
        .join("docs")
        .join("validation")
        .join("substrate_math_performance")
        .join("test-harness")
        .join("vectors")
        .join("locuskit")
        .join(file_name)
}

// ---------------------------------------------------------------------------
// JSON field helpers
// ---------------------------------------------------------------------------

/// Extract a required string field from a JSON object.
pub(super) fn str_field<'a>(v: &'a Value, field: &str, case_id: &str) -> &'a str {
    v[field]
        .as_str()
        .unwrap_or_else(|| panic!("[{}] missing string field '{}'", case_id, field))
}

/// Extract a required usize field from a JSON object.
pub(super) fn usize_field(v: &Value, field: &str, case_id: &str) -> usize {
    v[field]
        .as_u64()
        .unwrap_or_else(|| panic!("[{}] missing numeric field '{}'", case_id, field)) as usize
}
