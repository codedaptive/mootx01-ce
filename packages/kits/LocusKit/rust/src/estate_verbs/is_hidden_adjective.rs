/// A restricted or secret drawer is dealt into hidden chests and placed only
/// among them (`NodeStore::placement_parent`). The adjective sensitivity
/// (bits 6–11 of the adjective bitmap) is the field the read-side
/// containment gate enforces, so it is the one that decides what an
/// ungranted caller can see and therefore the one placement keys on.
pub(crate) fn is_hidden_adjective(sensitivity: crate::adjectives::AdjectiveSensitivity) -> bool {
    matches!(sensitivity, crate::adjectives::AdjectiveSensitivity::Restricted | crate::adjectives::AdjectiveSensitivity::Secret)
}
