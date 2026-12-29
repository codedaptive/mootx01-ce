// codechi:test zit
use super::sample;

#[test]
fn exportability_accessor_reads_bits_12_17() {
    use crate::adjectives::AdjectiveExportability;
    let mut d = sample();
    // Default → Private (raw 0).
    assert_eq!(d.exportability(), AdjectiveExportability::Private);
    // Public (raw 32) at bits 12–17.
    d.adjective_bitmap = AdjectiveExportability::Public.raw_value() << 12;
    assert_eq!(d.exportability(), AdjectiveExportability::Public);
    // Sensitivity at bits 6–11 must not bleed into exportability read.
    d.adjective_bitmap = (AdjectiveExportability::Public.raw_value() << 12)
        | (crate::adjectives::AdjectiveSensitivity::Restricted.raw_value() << 6);
    assert_eq!(d.exportability(), AdjectiveExportability::Public);
}

#[test]
fn exportability_accessor_unknown_raw_falls_back_to_private() {
    // A raw value of 1 at bits 12–17 is reserved; must fall back to Private.
    let mut d = sample();
    d.adjective_bitmap = 1i64 << 12; // raw 1 is not a legal exportability value
    assert_eq!(
        d.exportability(),
        crate::adjectives::AdjectiveExportability::Private
    );
}
