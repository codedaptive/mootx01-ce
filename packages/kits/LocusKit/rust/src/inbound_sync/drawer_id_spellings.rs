use super::*;

/// Every spelling of an inbound drawers row's `id`, as the values a lookup
/// matches: text in each of its [`crate::id_binding::text_id_spellings`], a
/// `Uuid` value in each of its [`crate::id_binding::id_spellings`], any other
/// value as sent. `None` for a row of another table, or one with no `id` (the
/// storage refuses it).
pub(super) fn drawer_id_spellings(t: &str, v: &BTreeMap<String, TypedValue>) -> Option<Vec<TypedValue>> {
    if t != "drawers" { return None; }
    Some(match v.get("id")? {
        TypedValue::Text(text) => crate::id_binding::text_id_spellings(text).into_iter().map(TypedValue::Text).collect(),
        TypedValue::Uuid(uuid) => crate::id_binding::id_spellings(uuid).into_iter().map(TypedValue::Text).collect(),
        other => vec![other.clone()],
    })
}
