use super::*;

pub(super) fn text_value(row: &StorageRow, name: &str) -> String {
    match row.get(name) {
        Some(TypedValue::Text(s)) => s.clone(),
        Some(TypedValue::Uuid(u)) => locus_kit::drawer_fingerprint::uuid_text(u),
        _ => String::new(),
    }
}
