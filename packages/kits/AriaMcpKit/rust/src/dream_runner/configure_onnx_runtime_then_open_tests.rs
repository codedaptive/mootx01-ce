// codechi:test zit
//! Tests for `configure_onnx_runtime_then_open`: the configure-before-open order, local and federated.

use super::configure_onnx_runtime_then_open;

/// Checks the helper's estate-directory configure-before-open order with
/// injected callbacks. `tests/onnx_runtime_load_dream_tests.rs` checks the
/// configured path after the real cycle returns.
#[test]
fn dream_records_the_onnx_runtime_path_from_the_estate_directory_before_it_opens() {
    use std::cell::RefCell;
    use std::path::Path;

    let log = RefCell::new(Vec::new());
    let opening = crate::estate_registry::EstateOpening::TRANSIENT;
    let result = configure_onnx_runtime_then_open(
        "/estates/one/estate.sqlite",
        "owner-a",
        opening.clone(),
        |path: Option<&Path>| {
            log.borrow_mut().push(format!("configure:{}", path.map_or_else(|| "none".to_string(), |p| p.display().to_string())));
        },
        |path: &str, owner: &str, actual_opening: crate::estate_registry::EstateOpening| {
            assert_eq!(actual_opening, opening);
            log.borrow_mut().push(format!("open:{path}:{owner}"));
            Err("fake open".to_string())
        },
    );

    assert_eq!(*log.borrow(), ["configure:/estates/one", "open:/estates/one/estate.sqlite:owner-a"]);
    match result {
        Err(error) => assert_eq!(error, "fake open"),
        Ok(_) => panic!("expected the open error"),
    }
}

/// Checks the helper's federated configure-before-open order with injected
/// callbacks. `tests/onnx_runtime_load_dream_tests.rs` checks the configured
/// path after the real cycle returns.
#[test]
fn federated_dream_records_the_onnx_runtime_path_from_no_estate_directory_before_it_opens() {
    use std::cell::RefCell;
    use std::path::Path;

    let log = RefCell::new(Vec::new());
    let opening = crate::estate_registry::EstateOpening { federate: true, ..crate::estate_registry::EstateOpening::TRANSIENT };
    let result = configure_onnx_runtime_then_open(
        "/estates/one/estate.sqlite",
        "owner-a",
        opening.clone(),
        |path: Option<&Path>| {
            log.borrow_mut().push(format!("configure:{}", path.map_or_else(|| "none".to_string(), |p| p.display().to_string())));
        },
        |path: &str, owner: &str, actual_opening: crate::estate_registry::EstateOpening| {
            assert_eq!(actual_opening, opening);
            log.borrow_mut().push(format!("open:{path}:{owner}"));
            Err("fake open".to_string())
        },
    );

    assert_eq!(*log.borrow(), ["configure:none", "open:/estates/one/estate.sqlite:owner-a"]);
    match result {
        Err(error) => assert_eq!(error, "fake open"),
        Ok(_) => panic!("expected the open error"),
    }
}
