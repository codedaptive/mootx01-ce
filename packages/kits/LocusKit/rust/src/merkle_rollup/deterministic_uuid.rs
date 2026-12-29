use uuid::Uuid;

/// Convert a drawer string ID to a deterministic UUID.
/// Returns the UUID when the id is UUID text (`parse_uuid_text`: 36 bytes,
/// hyphenated, LOCUSKIT_SPEC B-7c); otherwise derives a stable UUID from
/// SHA-256 of the string (first 16 bytes with UUID v5 version and
/// variant bits set).
pub(crate) fn deterministic_uuid(string_id: &str) -> Uuid {
    if let Some(uuid) = persistence_kit::row_key_derivation::parse_uuid_text(string_id) {
        return uuid;
    }
    let hash = substrate_kernel::sha256::hash(string_id.as_bytes());
    let mut bytes = [0u8; 16];
    bytes.copy_from_slice(&hash[..16]);
    // Set version nibble (byte 6 high nibble) to 5.
    bytes[6] = (bytes[6] & 0x0F) | 0x50;
    // Set variant bits (byte 8 high 2 bits) to 10.
    bytes[8] = (bytes[8] & 0x3F) | 0x80;
    Uuid::from_bytes(bytes)
}
