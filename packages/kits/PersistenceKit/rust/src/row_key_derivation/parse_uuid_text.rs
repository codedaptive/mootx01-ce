//! parse_uuid_text: the one parser for UUID text that becomes a row key.

use uuid::Uuid;

/// The accepted UUID text (LOCUSKIT_SPEC B-7c): exactly 36 bytes, hyphenated,
/// either letter case; `None` for any other text. The one parser for a UUID
/// read from text that becomes a row key, a lineage, or a merkle node id.
///
/// The length check comes first because `Uuid::try_parse` also accepts the simple,
/// braced and urn forms; the 36-byte check matches the Swift port's
/// `UUID(uuidString:)`, so both ports accept exactly the same text.
pub fn parse_uuid_text(text: &str) -> Option<Uuid> {
    if text.len() != 36 {
        return None;
    }
    Uuid::try_parse(text).ok()
}
