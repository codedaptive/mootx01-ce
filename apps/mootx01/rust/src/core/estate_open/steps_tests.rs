// codechi:test zut
use super::*;
use std::fs;
use std::path::Path;

/// The step list matches the JSON fixture both ports share.
#[test]
fn step_list_matches_fixture() {
    let fixture_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../Tests/Fixtures/estate_open_steps.json");
    let raw = fs::read_to_string(&fixture_path).unwrap_or_else(|e| {
        panic!("cannot read {}: {e}", fixture_path.display())
    });
    // The fixture is a compact JSON array of strings.
    let fixture: Vec<String> = serde_json::from_str(&raw).unwrap_or_else(|e| {
        panic!("cannot parse estate_open_steps.json: {e}")
    });
    let got: Vec<&str> = STEPS.to_vec();
    assert_eq!(
        got, fixture,
        "STEPS does not match Fixtures/estate_open_steps.json"
    );
}

/// Adoption step must precede catalog open in the step list.
///
/// A mutation that reorders STEPS fails here independently of the fixture
/// test, so the ordering invariant has two independent guards.
#[test]
fn adoption_precedes_catalog_open_in_step_list() {
    let adopt_idx = STEPS.iter().position(|&s| s == "windows_base_adoption")
        .expect("STEPS must include windows_base_adoption");
    let open_idx = STEPS.iter().position(|&s| s == "catalog_open")
        .expect("STEPS must include catalog_open");
    assert!(adopt_idx < open_idx, "windows_base_adoption must precede catalog_open");
}
