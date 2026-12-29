// codechi:test zit
use crate::community::manager_lane::manager_lane_refusal::ManagerLaneRefusal;
use crate::community::manager_lane::manager_lane_test_support::*;

#[test]
fn ninth_token_evicts_oldest() {
    let (gate, _) = test_gate();
    set_password(&gate, PASSWORD);
    let tokens: Vec<_> = (0..9).map(|_| login(&gate, PASSWORD).token).collect();
    assert_eq!(gate.authenticate(Some(&tokens[0])).err(), Some(ManagerLaneRefusal::TokenInvalid));
    for token in &tokens[1..=8] {
        assert!(gate.authenticate(Some(token)).is_ok());
    }
}
