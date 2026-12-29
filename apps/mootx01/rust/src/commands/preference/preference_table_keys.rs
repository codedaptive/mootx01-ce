//! commands/preference/preference_table_keys.rs — the estate preferences table rows `preference`
//! reads and writes, with their values.

use genius_locus_kit::estate_preference_table::EstatePreferenceRow;

/// The estate preferences table rows `preference` reads and writes, each with
/// its values. Unset prints `default`.
pub(crate) const PREFERENCE_TABLE_KEYS: [(EstatePreferenceRow, &[&str]); 4] = [
    (EstatePreferenceRow::FactJudge, &["on", "off"]),
    (EstatePreferenceRow::FactThresholdMode, &["bins", "curves"]),
    (EstatePreferenceRow::FactReceiptBypass, &["on", "off"]),
    (EstatePreferenceRow::FactExtractorUnit, &["gpu", "neural_engine"]),
];
