//! Bulk-exportable and public-adjective predicates.
use super::*;

/// Whether a stored adjective bitmap's exportability (bits 12-17) is exactly
/// public (32). Any other raw, off-scale ones included, is not public: the
/// exportable-only tombstone gate fails closed, as
/// `AdjectiveExportability` decodes an unknown raw as private.
pub(super) fn is_public_adjective(adjective: i64) -> bool {
    bit_field::extract_field(adjective, 12, 6) == crate::adjectives::AdjectiveExportability::Public as i64
}

/// Sensitivity raw values (bits 6–11 of `adjectiveBitmap`) that are bulk-exportable:
/// normal (0) and elevated (16), the two declared tiers `is_bulk_exportable` admits.
/// Every other raw is excluded, undeclared ones included, because an undeclared raw
/// reads as secret (`AdjectiveSensitivity::from_raw`). This is an allow-list of the
/// declared tiers, not the complement of restricted and secret, so an undeclared raw
/// is never counted (LOCUSKIT_SPEC § B-8c).
pub(super) fn bulk_exportable(table: &str) -> StoragePredicate {
    use crate::adjectives::AdjectiveSensitivity;
    let mask = 0x3F_i64 << 6;
    StoragePredicate::Or(
        [AdjectiveSensitivity::Normal, AdjectiveSensitivity::Elevated].into_iter()
            .map(|sensitivity| StoragePredicate::BitwiseEq {
                column: Column::new(table, "adjectiveBitmap"),
                expected: sensitivity.raw_value() << 6,
                mask,
            })
            .collect(),
    )
}
