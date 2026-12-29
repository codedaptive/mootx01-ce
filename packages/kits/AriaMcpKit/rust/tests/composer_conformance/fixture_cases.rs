// codechi:test rit
//! Drives every case of the shared composer fixture through `verify_case`.

use crate::composer_fixture_support::fixture_path;

use super::verify_case::verify_case;

// ─── fixture loading ──────────────────────────────────────────────────────────

fn load_cases() -> Vec<serde_json::Value> {
    let path = fixture_path();
    let data = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read fixture at {}: {}", path.display(), e));
    let root: serde_json::Value = serde_json::from_str(&data)
        .expect("composer_fixtures.json must be valid JSON");
    root["cases"]
        .as_array()
        .expect("fixture must have a 'cases' array")
        .clone()
}

// ─── test entry point ─────────────────────────────────────────────────────────

/// Drives every fixture case through the Rust result_composer and verifies
/// both the text payload and structuredContent against the golden values in
/// Tests/Conformance/composer_fixtures.json.
///
/// Each shape maps to one arm in `verify_case`. An unknown shape panics
/// with a descriptive message so the fixture and `verify_case` (verify_case.rs)
/// stay in sync.
#[test]
fn all_fixture_cases() {
    let cases = load_cases();
    assert!(!cases.is_empty(), "fixture must have at least one case");
    for tc in &cases {
        verify_case(tc);
    }
}
