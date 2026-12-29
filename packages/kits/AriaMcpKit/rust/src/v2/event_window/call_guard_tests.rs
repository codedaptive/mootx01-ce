// codechi:test rit
use serving_lib::JsonValue;

use super::{configure, window, CallGuard};

/// A nested dispatch starts clean and the outer call's window is
/// restored when the inner guard drops.
#[test]
fn guard_isolates_nested_calls() {
    let _outer = CallGuard::new();
    configure(Some(JsonValue::String("2024-01-01".into())), None);
    {
        let _inner = CallGuard::new();
        assert_eq!(window(), Ok(None), "the inner call does not inherit the outer window");
    }
    assert!(window().unwrap().is_some(), "the outer window is restored");
}
