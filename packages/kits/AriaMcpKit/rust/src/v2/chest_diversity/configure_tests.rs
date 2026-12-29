// codechi:test rit
use super::{configure, value, CallGuard};
use serving_lib::JsonValue;

/// The call value parses on and off and ignores any other spelling.
#[test]
fn call_value_parses_on_off_and_ignores_the_rest() {
    let _guard = CallGuard::new();
    configure(Some(JsonValue::String("on".into())));
    assert_eq!(value(), Some(true));
    configure(Some(JsonValue::String("off".into())));
    assert_eq!(value(), Some(false));
    configure(Some(JsonValue::String("sideways".into())));
    assert_eq!(value(), None, "an unrecognised value is ignored, not an error");
    configure(None);
    assert_eq!(value(), None);
}
