/// Uppercase, hyphenated UUID text matching Swift's `UUID.uuidString` byte for byte
/// for fingerprint hash input (LOCUSKIT_SPEC § 5 B-7c), lineage IDs in supersession
/// and fold-in audit reasons, and container IDs reported by `chests_in` and
/// `containers_in`. This does not change how an ID is stored.
pub fn uuid_text(id: &uuid::Uuid) -> String {
    id.hyphenated().encode_upper(&mut uuid::Uuid::encode_buffer()).to_owned()
}
