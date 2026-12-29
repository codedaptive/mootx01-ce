//! `parse_hyphenated_uuid`: the one UUID spelling a note's `moot_id` may use.

use uuid::Uuid;

/// Parses `value` only in the hyphenated 8-4-4-4-12 form (hex digits in any
/// case), as Swift's `UUID(uuidString:)` does (S-567). `Uuid::parse_str` alone
/// also takes the simple, braced and urn forms, which Swift refuses; the shape
/// check below keeps the two ports reading the same ids.
pub(crate) fn parse_hyphenated_uuid(value: &str) -> Option<Uuid> {
    let well_formed = value.len() == 36
        && value.bytes().enumerate().all(|(offset, byte)| match offset {
            8 | 13 | 18 | 23 => byte == b'-',
            _ => byte.is_ascii_hexdigit(),
        });
    if !well_formed {
        return None;
    }
    Uuid::parse_str(value).ok()
}
