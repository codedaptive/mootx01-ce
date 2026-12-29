// codechi:test zit
//! DrawerFeatureFlags (bits 12-23), the vault-class bit 30 and the raw-AND
//! `has_feature_flag`.

use locus_kit::drawer_operational::DrawerFeatureFlags;
use super::support::conformance_drawer;

// ============================================================
// DrawerFeatureFlags (cookbook §2.4 bits 12-23)
// ============================================================

const FEATURE_FLAG_TABLE: &[(i64, i32, &str)] = &[
    (DrawerFeatureFlags::HAS_ATTACHMENTS, 12, "HAS_ATTACHMENTS"),
    (DrawerFeatureFlags::HAS_VOICE, 13, "HAS_VOICE"),
    (DrawerFeatureFlags::HAS_IMAGE, 14, "HAS_IMAGE"),
    (DrawerFeatureFlags::HAS_LINKS, 15, "HAS_LINKS"),
    (DrawerFeatureFlags::IS_PINNED, 16, "IS_PINNED"),
    (DrawerFeatureFlags::IS_KEYSTONE, 17, "IS_KEYSTONE"),
    (DrawerFeatureFlags::IS_LOCKED_ZONE, 18, "IS_LOCKED_ZONE"),               // reserved
    (DrawerFeatureFlags::HAS_CURRENT_REPRESENTATION, 19, "HAS_CURRENT_REPRESENTATION"), // cookbook §2.4.1
];

#[test]
fn feature_flag_bit_positions_match_cookbook() {
    let mut mismatches: Vec<String> = Vec::new();
    for &(actual, expected_bit, name) in FEATURE_FLAG_TABLE {
        let expected: i64 = 1 << expected_bit;
        if actual != expected {
            mismatches.push(format!(
                "{} expected bit {} (={}), got {}",
                name, expected_bit, expected, actual
            ));
        }
    }
    assert!(
        mismatches.is_empty(),
        "DrawerFeatureFlags diverges from cookbook §2.4:\n{}",
        mismatches.join("\n")
    );
    assert_eq!(
        DrawerFeatureFlags::FIELD_MASK,
        0xFFF000,
        "FIELD_MASK should cover bits 12-23"
    );
}

// ============================================================
// Vault-class flag (LOCUSKIT_SPEC § operationalBitmap bit 30)
// ============================================================

/// Bit 30 is the vault-class mark, outside the feature region; the copy
/// accessor and the capture mask carry it.
#[test]
fn vault_class_at_bit_30() {
    assert_eq!(DrawerFeatureFlags::IS_VAULT_CLASS, 1 << 30);
    assert_eq!(DrawerFeatureFlags::CAPTURE_MASK, 0xFFF000 | (1 << 30));
    let d = conformance_drawer(
        DrawerFeatureFlags::IS_VAULT_CLASS
            | DrawerFeatureFlags::HAS_LINKS
            | DrawerFeatureFlags::SPAN_INDEXED
            | DrawerFeatureFlags::FACTS_EXTRACTED,
    );
    assert!(d.is_vault_class());
    assert_eq!(d.feature_flags(), DrawerFeatureFlags::HAS_LINKS);
    assert_eq!(
        d.capture_feature_flags(),
        DrawerFeatureFlags::IS_VAULT_CLASS | DrawerFeatureFlags::HAS_LINKS
    );
    assert!(!conformance_drawer(DrawerFeatureFlags::IS_LOCKED_ZONE).is_vault_class());
    assert!(d.has_feature_flag(DrawerFeatureFlags::IS_VAULT_CLASS), "a raw AND answers for bit 30, as Swift does");
}

/// `has_feature_flag` is a raw AND in both ports (LOCUSKIT_SPEC § operationalBitmap bit 30):
/// the same answer for a bit in
/// the capture channel (0), the feature region (18), the state-extension bit
/// (24) and the vault-class bit (30).
#[test]
fn has_feature_flag_answers_the_raw_bit_in_both_ports() {
    let positions = [0i64, 18, 24, 30];
    let all = positions.iter().fold(0i64, |acc, p| acc | (1 << p));
    for bitmap in [all, 0] {
        let d = conformance_drawer(bitmap);
        for position in positions {
            assert_eq!(d.has_feature_flag(1 << position), bitmap != 0, "bit {position}, bitmap {bitmap}");
        }
        assert_eq!(d.has_feature_flag(all), bitmap != 0, "the composition");
    }
    assert!(!conformance_drawer(1 << 30).has_feature_flag((1 << 30) | (1 << 18)), "every bit must be set");
}
