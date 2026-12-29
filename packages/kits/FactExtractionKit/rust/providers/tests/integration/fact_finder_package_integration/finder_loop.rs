use fact_extraction_kit_providers::FactFinderPackage;
use serde_json::{json, Value};
use sha2::Digest;
use std::collections::BTreeMap;

use super::support::{conformance, package};

fn loop_pin(bytes: &[u8]) -> String {
    format!("{:x}", sha2::Sha256::digest(bytes))
}

fn loop_package(pin: Option<Value>, contents: Option<&[u8]>) -> tempfile::TempDir {
    let edits = pin.map(|value| vec![json!({"target": "manifest", "path": ["finder_loop_sha256"], "value": value})]).unwrap_or_default();
    let dir = package(&edits, "gliclass-onnx");
    if let Some(bytes) = contents {
        std::fs::write(dir.path().join(fact_extraction_kit_providers::fact_finders::FINDER_LOOP_FILE), bytes).unwrap();
    }
    dir
}

#[test]
fn finder_loop_unpinned_file_is_ignored() {
    assert_eq!(fact_extraction_kit_providers::fact_finders::FINDER_LOOP_FILE, "finder_loop.json");
    let dir = loop_package(None, Some(b"not JSON"));
    let package = FactFinderPackage::load(dir.path(), None).unwrap();
    assert_eq!(package.finder_loop, None);
}

#[test]
fn finder_loop_pinned_file_loads_parameters() {
    let bytes = std::fs::read(conformance().join("finder_loop_params_r5.json")).unwrap();
    let dir = loop_package(Some(json!(loop_pin(&bytes))), Some(&bytes));
    let package = FactFinderPackage::load(dir.path(), None).unwrap();
    let expected = Some(fact_extraction_kit_providers::fact_finder_loop::FactFinderLoopParameters::from_json(&bytes).unwrap());
    assert_eq!(package.finder_loop, expected);
    let package = package.with_quality_levels(&BTreeMap::new()).unwrap();
    assert_eq!(package.finder_loop, expected);
}

#[test]
fn finder_loop_pin_mismatch_is_refused() {
    let dir = loop_package(Some(json!("0".repeat(64))), Some(b"{}"));
    assert_eq!(FactFinderPackage::load(dir.path(), None).unwrap_err(), "invalid finder loop parameters");
}

#[test]
fn finder_loop_pinned_missing_file_is_refused() {
    let dir = loop_package(Some(json!("0".repeat(64))), None);
    assert_eq!(FactFinderPackage::load(dir.path(), None).unwrap_err(), "invalid finder loop parameters");
}

#[test]
fn finder_loop_pinned_invalid_parameters_pass_through_refusal() {
    let bytes = b"[]";
    let dir = loop_package(Some(json!(loop_pin(bytes))), Some(bytes));
    assert_eq!(FactFinderPackage::load(dir.path(), None).unwrap_err(),
        "invalid finder loop parameters: not a well-formed JSON object");
}

#[test]
fn finder_loop_non_string_pin_fails_manifest_decode() {
    let dir = loop_package(Some(json!(1)), None);
    assert_eq!(FactFinderPackage::load(dir.path(), None).unwrap_err(), "invalid finder package manifest");
}
