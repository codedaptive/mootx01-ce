/// Normalise a raw tunnel/drawer id string to lowercase-canonical UUID form.
/// Returns the lowercased string as-is when it does not parse as a UUID —
/// keeping an opaque id visible rather than silently dropping it.
pub(super) fn canonical_uuid_str(id: &str) -> String {
    // Attempt UUID normalisation; fall back to plain lowercase so odd-shaped ids
    // remain visible in the response rather than vanishing.
    use uuid::Uuid;
    Uuid::parse_str(id).map(|u| u.hyphenated().to_string()).unwrap_or_else(|_| id.to_lowercase())
}
