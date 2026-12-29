// codechi:test zit
use super::support::p_with;
use crate::tunnel::Tunnel;

// ─── Provenance accessor tests ──────────

#[test]
fn is_dreamed_is_bit_zero_of_provenance_bitmap() {
    let t = p_with(0);
    assert!(!t.is_dreamed(), "default provenance is declared (not dreamed)");
    let dreamed = t.with_dreamed_provenance();
    assert!(dreamed.is_dreamed(), "with_dreamed_provenance must set bit 0");
    assert_eq!(dreamed.provenance_bitmap & 1, 1);
}

#[test]
fn with_dreamed_provenance_does_not_disturb_operational_bitmap() {
    let mut t = p_with(0);
    t.operational_bitmap = 0b111; // bits 0–2 set (direction raw 7 is reserved); the stamp must leave them alone
    let dreamed = t.with_dreamed_provenance();
    assert_eq!(
        dreamed.operational_bitmap,
        0b111,
        "operational_bitmap must be unchanged by provenance stamp"
    );
}

#[test]
fn declared_tunnel_never_dreamed_by_default() {
    let t = Tunnel::new(
        "d".to_string(),
        "w".to_string(),
        "r".to_string(),
        "w".to_string(),
        "r".to_string(),
        "label".to_string(),
        "u".to_string(),
        0,
    );
    assert!(!t.is_dreamed());
    assert!(!t.is_retired());
}

#[test]
fn is_dreamed_bit_matches_swift_constant() {
    // Bit 0: 1 << 0 = 1.
    assert_eq!(Tunnel::IS_DREAMED_BIT, 1);
}
