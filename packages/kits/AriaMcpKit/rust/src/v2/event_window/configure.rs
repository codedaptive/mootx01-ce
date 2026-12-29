use serving_lib::JsonValue;

use super::call::CALL;
use super::parse::parse;

/// Parks the parse outcome of the two raw argument values for this call.
pub(crate) fn configure(start: Option<JsonValue>, end: Option<JsonValue>) {
    let parsed = parse(start.as_ref(), end.as_ref());
    CALL.with(|s| *s.borrow_mut() = parsed);
}
