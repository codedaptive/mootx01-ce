use super::call::CALL;

pub(crate) fn configure(value: Option<serving_lib::JsonValue>) {
    let parsed = match value.as_ref().and_then(|v| v.as_str()) {
        Some("on") => Some(true),
        Some("off") => Some(false),
        _ => None,
    };
    CALL.with(|s| *s.borrow_mut() = parsed);
}
