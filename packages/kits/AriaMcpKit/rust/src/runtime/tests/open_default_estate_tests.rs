// codechi:test zit
/// Checks the helper's configure-before-open order with injected callbacks.
/// `tests/onnx_runtime_load_serve_tests.rs` checks the configured path after
/// the real serve returns.
#[test]
fn serve_records_the_onnx_runtime_path_before_it_opens_the_default_estate() {
    use std::cell::RefCell;
    use std::path::Path;
    use crate::estate_registry::EstateOpening;
    use crate::server::RuntimeEstate;

    let log = RefCell::new(Vec::new());
    let result = crate::runtime::open_default_estate(
        RuntimeEstate::InMemory { opening: EstateOpening::TRANSIENT },
        Path::new("/settings/default"),
        |path: Option<&Path>| {
            log.borrow_mut().push(format!("configure:{}", path.map_or_else(|| "none".to_string(), |p| p.display().to_string())));
        },
        |estate: RuntimeEstate| {
            assert!(matches!(estate, RuntimeEstate::InMemory { opening } if opening == EstateOpening::TRANSIENT));
            log.borrow_mut().push("open".to_string());
            Err("fake open".to_string())
        },
    );

    assert_eq!(*log.borrow(), ["configure:/settings/default", "open"]);
    match result {
        Err(error) => assert_eq!(error, "fake open"),
        Ok(_) => panic!("expected the open error"),
    }
}
