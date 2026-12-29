// codechi:test zit
use crate::community::manager_lane::manager_lane_refusal::ManagerLaneRefusal;
use crate::community::manager_lane::manager_lane_test_support::*;

#[test]
fn missing_and_unknown_tokens() {
    let (gate, _) = test_gate();
    assert_eq!(gate.authenticate(None).err(), Some(ManagerLaneRefusal::TokenMissing));
    assert_eq!(gate.authenticate(Some("")).err(), Some(ManagerLaneRefusal::TokenMissing));
    assert_eq!(gate.authenticate(Some("unknown")).err(), Some(ManagerLaneRefusal::TokenInvalid));
    assert_eq!(gate.start_exchange(&first_message()).err(), Some(ManagerLaneRefusal::PasswordNotSet));
}

#[test]
fn idle_token_expires() {
    let (gate, clock) = test_gate();
    set_password(&gate, PASSWORD);
    let token = login(&gate, PASSWORD).token;
    clock.advance(1801);
    assert_eq!(gate.authenticate(Some(&token)).err(), Some(ManagerLaneRefusal::TokenInvalid));
}

#[test]
fn absolute_token_expiry_despite_activity() {
    let (gate, clock) = test_gate();
    set_password(&gate, PASSWORD);
    let token = login(&gate, PASSWORD).token;
    for _ in 0..24 {
        clock.advance(1800);
        assert!(gate.authenticate(Some(&token)).is_ok());
    }
    clock.advance(1);
    assert_eq!(gate.authenticate(Some(&token)).err(), Some(ManagerLaneRefusal::TokenInvalid));
}
