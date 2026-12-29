// codechi:test rit
use super::{configure, value, CallGuard};
use serving_lib::JsonValue;

/// A nested dispatch starts clean and the outer call's value is restored
/// when the inner guard drops.
#[test]
fn guard_isolates_nested_calls() {
    let _outer = CallGuard::new();
    configure(Some(JsonValue::String("on".into())));
    {
        let _inner = CallGuard::new();
        assert_eq!(value(), None, "the inner call does not inherit the outer modifier");
    }
    assert_eq!(value(), Some(true), "the outer value is restored");
}
