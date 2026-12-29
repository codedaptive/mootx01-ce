use uuid::Uuid;

/// Canonical v2 UUID wire spelling: lowercase, hyphenated hexadecimal.
pub fn canonical_uuid(value: Uuid) -> String {
    value.hyphenated().to_string()
}
