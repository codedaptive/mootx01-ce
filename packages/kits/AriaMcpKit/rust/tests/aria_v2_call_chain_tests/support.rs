//! Setup shared by the call-chain tests: the argument builder, the marker
//! transform and the hook error double.

use serving_lib::JsonValue;
use aria_mcp::v2::call_chain::TransformHook;
use serde_json::Value as SjValue;

/// Build a `JsonValue::Object` from pairs without a BTreeMap literal.
pub(super) fn jobj(pairs: impl IntoIterator<Item = (&'static str, JsonValue)>) -> JsonValue {
    JsonValue::Object(pairs.into_iter().map(|(k, v)| (k.to_owned(), v)).collect())
}

/// An egress transform that appends `marker` to a `SjValue::String` result.
/// Used across multiple tests to prove a hook ran and to track order.
pub(super) fn append_marker(marker: &'static str) -> TransformHook {
    Box::new(move |_, result, _| {
        if let SjValue::String(s) = result {
            Ok(SjValue::String(format!("{s}{marker}")))
        } else {
            Ok(result)
        }
    })
}

/// An error type for test doubles.
#[derive(Debug)]
struct TestHookError(String);
impl std::fmt::Display for TestHookError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "test hook error: {}", self.0)
    }
}
impl std::error::Error for TestHookError {}
pub(super) fn test_err(label: &str) -> Box<dyn std::error::Error + Send + Sync> {
    Box::new(TestHookError(label.to_owned()))
}
