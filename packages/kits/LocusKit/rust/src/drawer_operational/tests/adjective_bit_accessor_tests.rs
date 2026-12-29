// codechi:test zit
use super::sample;

#[test]
fn dreaming_recalc_required_is_adjective_bit_26() {
    let mut d = sample();
    // Default — no recalc owed.
    assert!(!d.dreaming_recalc_required());
    // Set bit 26 in adjective_bitmap.
    d.adjective_bitmap = 1i64 << 26;
    assert!(d.dreaming_recalc_required());
    // Adjacent bit must not trigger.
    d.adjective_bitmap = 1i64 << 25;
    assert!(!d.dreaming_recalc_required());
    d.adjective_bitmap = 1i64 << 27;
    assert!(!d.dreaming_recalc_required());
}

#[test]
fn sealed_is_adjective_bit_27() {
    let mut d = sample();
    // Default — unsealed.
    assert!(!d.sealed());
    // Set bit 27 in adjective_bitmap.
    d.adjective_bitmap = 1i64 << 27;
    assert!(d.sealed());
    // Adjacent bit must not trigger.
    d.adjective_bitmap = 1i64 << 26;
    assert!(!d.sealed());
    d.adjective_bitmap = 1i64 << 28;
    assert!(!d.sealed());
}

#[test]
fn adjective_bits_independent_across_fields() {
    // Verify that state, sensitivity, exportability, trust, dreaming_recalc,
    // and sealed all decode from independent bit ranges with no cross-field
    // leakage. Compose a bitmap with all axes at non-zero values and check
    // each accessor independently.
    use crate::adjectives::{
        AdjectiveExportability, AdjectiveSensitivity, State, Trust,
    };
    let mut d = sample();
    // State = Tombstoned (raw 33 at bits 0–5)
    // Sensitivity = Secret (raw 48 at bits 6–11)
    // Exportability = Public (raw 32 at bits 12–17)
    // Trust = Canonical (raw 3 at bits 18–23)
    // dreaming_recalc_required = true (bit 26)
    // sealed = true (bit 27)
    d.adjective_bitmap = State::Tombstoned.raw_value()
        | (AdjectiveSensitivity::Secret.raw_value() << 6)
        | (AdjectiveExportability::Public.raw_value() << 12)
        | (Trust::Canonical.raw_value() << 18)
        | (1i64 << 26)
        | (1i64 << 27);
    assert_eq!(d.state(), State::Tombstoned);
    assert_eq!(d.adjective_sensitivity(), AdjectiveSensitivity::Secret);
    assert_eq!(d.exportability(), AdjectiveExportability::Public);
    assert_eq!(d.trust(), Trust::Canonical);
    assert!(d.dreaming_recalc_required());
    assert!(d.sealed());
    // Cluster predicates must reflect the composed state (Tombstoned → terminal).
    assert!(d.is_terminal());
    assert!(!d.is_currently_believed());
    assert!(!d.is_knew_past());
}
