// codechi:test zit
use crate::community::manager_lane::manager_lane_refusal::ManagerLaneRefusal;
use crate::community::manager_lane::manager_lane_test_support::*;

#[test]
fn setup_refusals_and_malformed_verifier_does_not_consume_window_or_throttle() {
    let (gate, _) = test_gate();
    let verifier = verifier(PASSWORD);
    assert_eq!(gate.set_verifier(Some("x"), &verifier.salt, 1, &verifier.stored_key, &verifier.server_key).err(), Some(ManagerLaneRefusal::NoSetupWindow));
    let code = gate.open_setup_window().unwrap();
    assert_eq!(gate.set_verifier(Some("wrong"), &verifier.salt, 1, &verifier.stored_key, &verifier.server_key).err(), Some(ManagerLaneRefusal::SetupCodeWrong));
    for _ in 0..2 {
        for (salt, count, stored, server) in [
            (&[][..], 1, &verifier.stored_key[..], &verifier.server_key[..]),
            (&verifier.salt[..], 2, &verifier.stored_key[..], &verifier.server_key[..]),
            (&verifier.salt[..], 1, &[][..], &verifier.server_key[..]),
            (&verifier.salt[..], 1, &verifier.stored_key[..], &[][..]),
        ] {
            assert_eq!(gate.set_verifier(Some(&code), salt, count, stored, server).err(), Some(ManagerLaneRefusal::VerifierMalformed));
        }
    }
    gate.set_verifier(Some(&code), &verifier.salt, 1, &verifier.stored_key, &verifier.server_key).unwrap();
    assert!(gate.authenticate(Some(&login(&gate, PASSWORD).token)).is_ok());
}

#[test]
fn reset_revokes_tokens() {
    let (gate, _) = test_gate();
    set_password(&gate, PASSWORD);
    let token = login(&gate, PASSWORD).token;
    set_password(&gate, "replacement-password");
    assert_eq!(gate.authenticate(Some(&token)).err(), Some(ManagerLaneRefusal::TokenInvalid));
}
