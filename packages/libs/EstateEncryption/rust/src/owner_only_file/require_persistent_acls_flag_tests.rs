// codechi:test zut
//! Host-independent checks of the volume access-list decision.

use super::require_persistent_acls_flag::require_persistent_acls_flag;
use std::io::ErrorKind;

#[test]
fn persistent_acls_decision_accepts_the_flag() {
    assert!(require_persistent_acls_flag(0x0000_0008).is_ok());
}

#[test]
fn persistent_acls_decision_refuses_zero() {
    let error = require_persistent_acls_flag(0).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Unsupported);
    assert_eq!(error.to_string(), "owner-only access list: the volume keeps no access lists");
}
