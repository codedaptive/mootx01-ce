// codechi:test zit
use crate::provenance::Confirmation;

// --- Confirmation raw values (cookbook §2.5 bits 18-23) ---

#[test]
fn confirmation_raw_values() {
    assert_eq!(Confirmation::Unconfirmed.raw_value(), 0);
    assert_eq!(Confirmation::UserConfirmed.raw_value(), 1);
    assert_eq!(Confirmation::AutomatedConfirmed.raw_value(), 2);
    assert_eq!(Confirmation::PeerConfirmed.raw_value(), 3);
    assert_eq!(Confirmation::ActuatorConfirmed.raw_value(), 4);
}

#[test]
fn confirmation_roundtrip_5_cases() {
    for v in 0i64..=4 {
        assert_eq!(Confirmation::from_raw(v).raw_value(), v);
    }
}

#[test]
fn confirmation_reserved_falls_back() {
    // Raws 5–63 reserved.
    assert_eq!(Confirmation::from_raw(5), Confirmation::Unconfirmed);
    assert_eq!(Confirmation::from_raw(63), Confirmation::Unconfirmed);
}
