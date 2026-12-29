//! Turns the withheld count on for this call when `report_withheld` is `true`.
use super::call_state::CALL;

pub(crate) fn configure(value: Option<serving_lib::JsonValue>) {
    CALL.with(|s| s.borrow_mut().enabled = value.as_ref().and_then(|v| v.as_bool()) == Some(true));
}
