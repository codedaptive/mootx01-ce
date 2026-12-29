/// Serialize an optional UUID as its UPPERCASE hyphenated string. Only reached when the option is
/// `Some` (the field is skipped entirely when `None`).
pub(super) fn serialize_uuid_uppercase<S: serde::Serializer>(
    id: &Option<uuid::Uuid>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match id {
        Some(u) => serializer.serialize_str(&u.hyphenated().to_string().to_uppercase()),
        None => serializer.serialize_none(),
    }
}
