// codechi:test zut
use crate::resident::vault_resident_config::VaultResidentConfig;

#[test]
fn config_defaults_to_ten_and_sixty_seconds() {
    let config = VaultResidentConfig::default();
    assert_eq!(config.poll_interval_seconds, 10);
    assert_eq!(config.estate_poll_seconds, 60);
}
