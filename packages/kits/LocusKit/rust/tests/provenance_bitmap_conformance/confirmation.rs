// codechi:test zit
//! Confirmation (cookbook §2.5 bits 18-23).

use locus_kit::provenance::Confirmation;

// ============================================================
// Confirmation (cookbook §2.5 bits 18-23)
// ============================================================

const CONFIRMATION_TABLE: &[(Confirmation, i64)] = &[
    (Confirmation::Unconfirmed, 0),
    (Confirmation::UserConfirmed, 1),
    (Confirmation::AutomatedConfirmed, 2),
    (Confirmation::PeerConfirmed, 3),
    (Confirmation::ActuatorConfirmed, 4),
];

#[test]
fn confirmation_raw_values_match_cookbook() {
    let mut mismatches: Vec<String> = Vec::new();
    for &(confirmation, expected) in CONFIRMATION_TABLE {
        if confirmation.raw_value() != expected {
            mismatches.push(format!(
                "Confirmation::{:?} expected raw={}, got {}",
                confirmation,
                expected,
                confirmation.raw_value()
            ));
        }
    }
    assert!(
        mismatches.is_empty(),
        "Confirmation diverges from cookbook §2.5:\n{}",
        mismatches.join("\n")
    );
}

#[test]
fn confirmation_field_position_bits_18_23() {
    for &(confirmation, expected) in CONFIRMATION_TABLE {
        let bitmap: i64 = expected << 18;
        let extracted = (bitmap >> 18) & 0x3F;
        assert_eq!(
            Confirmation::from_raw(extracted),
            confirmation,
            "provenance={} ({} << 18) should decode to {:?}",
            bitmap,
            expected,
            confirmation
        );
    }
}
