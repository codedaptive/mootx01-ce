// codechi:test zit
use crate::resident::vault_resident_error::VaultResidentError;

#[test]
fn require_poll_interval_refuses_zero_naming_the_setting() {
    assert_eq!(
        VaultResidentError::require_poll_interval("estate poll interval", 0),
        Err(VaultResidentError::InvalidPollInterval { setting: "estate poll interval".into(), seconds: 0 })
    );
}

#[test]
fn require_poll_interval_accepts_one_second() {
    assert_eq!(VaultResidentError::require_poll_interval("vault poll interval", 1), Ok(()));
}
