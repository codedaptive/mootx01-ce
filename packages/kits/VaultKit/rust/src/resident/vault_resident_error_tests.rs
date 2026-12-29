// codechi:test zut
use crate::resident::vault_resident_error::VaultResidentError;

#[test]
fn vault_not_found_error_has_contract_message() {
    fn requires_error<T: std::error::Error>() {}
    requires_error::<VaultResidentError>();
    let error = VaultResidentError::VaultNotFound { path: "/x/vault".into() };
    assert_eq!(error.to_string(), "VaultResidentService: vault directory not found at '/x/vault'");
}

#[test]
fn invalid_vault_poll_interval_error_has_contract_message() {
    let error =
        VaultResidentError::InvalidPollInterval { setting: "vault poll interval".into(), seconds: 0 };
    assert_eq!(
        error.to_string(),
        "VaultResidentService: the vault poll interval must be at least 1 second (got 0)"
    );
}

#[test]
fn invalid_estate_poll_interval_error_has_contract_message() {
    let error =
        VaultResidentError::InvalidPollInterval { setting: "estate poll interval".into(), seconds: 0 };
    assert_eq!(
        error.to_string(),
        "VaultResidentService: the estate poll interval must be at least 1 second (got 0)"
    );
}
