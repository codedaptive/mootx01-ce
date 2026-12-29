use persistence_kit::types::TypedValue;

use crate::drawer_fingerprint::uuid_text;

#[doc(hidden)]
pub fn storage_id_text(value: Option<&TypedValue>) -> Option<String> {
    match value {
        Some(TypedValue::Text(text)) => Some(text.clone()),
        Some(TypedValue::Uuid(id)) => Some(uuid_text(id)),
        _ => None,
    }
}
