use super::TypedValue;

impl TypedValue {
    pub(crate) fn is_stored_as_text(&self) -> bool {
        matches!(self, TypedValue::Text(_) | TypedValue::Uuid(_) | TypedValue::Timestamp(_))
    }
}
