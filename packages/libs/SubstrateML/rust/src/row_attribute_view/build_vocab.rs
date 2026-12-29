// row_attribute_view/build_vocab.rs
//
// `build_vocab`: the factory's shared field_path vocabulary.

use super::RowAuditEntry;


/// Build a sorted, capped vocabulary from all field_path strings.
/// Maximum 64 entries (6-bit field-index limit).
pub(super) fn build_vocab(entries: &[RowAuditEntry]) -> Vec<String> {
    let mut seen: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for e in entries {
        seen.insert(e.field_path.clone());
    }
    // BTreeSet is already sorted; take up to 64.
    seen.into_iter().take(64).collect()
}
