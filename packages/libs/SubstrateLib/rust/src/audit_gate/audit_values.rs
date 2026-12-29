// MARK: - SubstrateLib adjective vocabulary constants
//
// Typed const slices for the adjective vocabulary. Rust has no CaseIterable,
// so these slices serve that role: `basis()` (basis.rs) references them
// instead of inline integer literals, so adding a new adjective value means
// updating the constant in one place.
//
// Raw values must match LocusKit's types (State, AdjectiveSensitivity,
// AdjectiveExportability, Trust). The guardian-pair markers below name each one,
// but make check-guardian scans only Swift, so no check compares these literals.

// @guardian-pair: state-basis AUDIT_STATE_VALUES <-> State.allCases (raw set equality)
pub(super) const AUDIT_STATE_VALUES: &[i64] = &[0, 1, 2, 3, 16, 17, 18, 19, 32, 33];

// @guardian-pair: sensitivity-basis AUDIT_SENSITIVITY_VALUES <-> AdjectiveSensitivity.allCases (raw set equality)
pub(super) const AUDIT_SENSITIVITY_VALUES: &[i64] = &[0, 16, 32, 48];

// @guardian-pair: exportability-basis AUDIT_EXPORTABILITY_VALUES <-> AdjectiveExportability.allCases (raw set equality)
pub(super) const AUDIT_EXPORTABILITY_VALUES: &[i64] = &[0, 32];

// @guardian-pair: trust-basis AUDIT_TRUST_VALUES <-> Trust.allCases (raw set equality)
pub(super) const AUDIT_TRUST_VALUES: &[i64] = &[0, 1, 2, 3, 4, 5, 6];
