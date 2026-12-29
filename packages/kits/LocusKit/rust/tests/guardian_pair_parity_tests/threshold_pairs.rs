// codechi:test zit
//! Raw adjective values used by the I-22 and S-1 thresholds.

use locus_kit::adjectives::{AdjectiveExportability, AdjectiveSensitivity, Trust};

#[test]
fn pair_5a_i22_sensitivity_raw_is_48() {
    assert_eq!(AdjectiveSensitivity::Secret as i64, 48, "I-22 sensitivity drift");
}

#[test]
fn pair_5b_i22_exportability_raw_is_32() {
    assert_eq!(AdjectiveExportability::Public as i64, 32, "I-22 exportability drift");
}

#[test]
fn pair_6_s1_trust_threshold_is_3() {
    assert_eq!(Trust::Canonical as i64, 3, "S-1 trust threshold drift");
}
