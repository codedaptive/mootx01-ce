//! `parse_wire_uuid`: a wire UUID in the one form Swift accepts.

use uuid::Uuid;

/// Parses a wire UUID the way Swift's `UUID(uuidString:)` does: only the
/// 36-character 8-4-4-4-12 hyphenated hex form, in either case. The simple,
/// braced and URN forms `Uuid::parse_str` also accepts are refused.
pub fn parse_wire_uuid(raw: &str) -> Option<Uuid> {
    let well_formed = raw.len() == 36
        && raw.bytes().enumerate().all(|(index, byte)| match index {
            8 | 13 | 18 | 23 => byte == b'-',
            _ => byte.is_ascii_hexdigit(),
        });
    if !well_formed {
        return None;
    }
    Uuid::parse_str(raw).ok()
}

#[cfg(test)] #[path = "parse_wire_uuid_tests.rs"] mod tests;
