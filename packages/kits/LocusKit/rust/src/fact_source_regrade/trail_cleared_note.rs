use super::*;

/// The note for `fields` ([`trail_cleared_fields`]):
/// [`TRAIL_CLEARED_NOTE_PREFIX`] then the names joined by `", "`.
pub fn trail_cleared_note(fields: &[&str]) -> String {
    format!("{TRAIL_CLEARED_NOTE_PREFIX}{}", fields.join(", "))
}
