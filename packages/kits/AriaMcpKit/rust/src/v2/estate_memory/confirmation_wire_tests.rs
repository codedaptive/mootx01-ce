// codechi:test rit
use locus_kit::provenance::Confirmation;
use super::confirmation_wire::confirmation_wire;

#[test]
fn confirmation_names_match_swift_case_spelling() {
    assert_eq!(confirmation_wire(Confirmation::Unconfirmed), "unconfirmed");
    assert_eq!(confirmation_wire(Confirmation::UserConfirmed), "userConfirmed");
    assert_eq!(confirmation_wire(Confirmation::AutomatedConfirmed), "automatedConfirmed");
    assert_eq!(confirmation_wire(Confirmation::PeerConfirmed), "peerConfirmed");
    assert_eq!(confirmation_wire(Confirmation::ActuatorConfirmed), "actuatorConfirmed");
}
