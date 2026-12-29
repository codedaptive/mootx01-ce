// codechi:test zut
use super::*;

#[test]
fn authentication_wire_values() {
    assert_eq!(LanAuthentication::Valid.wire(), "valid");
    assert_eq!(LanAuthentication::Expired.wire(), "expired");
    assert_eq!(LanAuthentication::NotObtained.wire(), "notObtained");
}
