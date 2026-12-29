/// Whether an exportability field (bits 12-17) is public: raw 32 exactly. Any
/// other raw reads private, as `AdjectiveExportability` decodes it.
pub fn is_public(adjective: i64) -> bool {
    (adjective >> 12) & 63 == 32
}
