use super::*;

#[doc(hidden)]
pub fn text(value: Option<&TypedValue>) -> String {
    match value {
        Some(TypedValue::Text(s)) => s.clone(),
        _ => String::new(),
    }
}
