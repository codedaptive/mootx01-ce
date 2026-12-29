// codechi:test zit
use super::support::{request, seed, NOW};

#[test]
fn missing_ri_never_falls_back() {
    let seed = seed(false);
    let result = seed.coord.query_signal(&seed.handle, request(&seed), NOW + 1).unwrap();
    assert!(result.items.is_empty());
    assert_eq!(result.read_receipt.availability, "missing");
    assert_eq!(result.read_receipt.fallback, "none");
    assert!(result.read_receipt.applied_signal.is_none());
    assert_eq!(seed.calls.count("graph"), 0);
    assert_eq!(seed.calls.count("arctic"), 0);
}

#[test]
fn unsupported_model_never_executes_a_different_provider() {
    let seed = seed(true);
    let mut req = request(&seed);
    req.signal.model = "not-a-supported-signal".into();
    let result = seed.coord.query_signal(&seed.handle, req, NOW + 1).unwrap();
    assert!(result.items.is_empty());
    assert_eq!(result.read_receipt.availability, "unsupported");
    assert!(result.read_receipt.applied_signal.is_none());
    assert_eq!(result.read_receipt.fallback, "none");
    assert_eq!(seed.calls.count(&format!("{}.float", seed.fixture.model)), 0);
    assert_eq!(seed.calls.count(&format!("{}.float", seed.fixture.excluded_model)), 0);
}

#[test]
fn invalid_modes_fail_before_any_provider_executes() {
    let seed = seed(true);
    for mode in &seed.fixture.invalid_modes {
        let mut req = request(&seed);
        req.mode = mode.clone();
        assert!(seed.coord.query_signal(&seed.handle, req, NOW + 1).is_err(), "mode {mode:?} must fail");
    }
    assert_eq!(seed.calls.count(&format!("{}.float", seed.fixture.model)), 0);
    assert_eq!(seed.calls.count(&format!("{}.float", seed.fixture.excluded_model)), 0);
}
