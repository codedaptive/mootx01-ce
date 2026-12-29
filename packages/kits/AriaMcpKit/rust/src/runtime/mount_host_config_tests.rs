use super::mount_host_config::mount_host_config;
use crate::estate_host::EstateHostOwnership;
use crate::estate_registry::EstateOpening;
use crate::server::RuntimeEstate;
use moot_product_identity::settings::ProductSettings;
use std::path::PathBuf;

#[test]
fn mount_host_config_carries_the_mount_secret() {
    let settings = ProductSettings::default();
    for (estate, expected) in [
        (
            RuntimeEstate::Postgresql {
                connection_string: "host=mount password=test".into(),
                opening: EstateOpening::TRANSIENT,
            },
            Some("host=mount password=test"),
        ),
        (RuntimeEstate::InMemory { opening: EstateOpening::TRANSIENT }, None),
    ] {
        let config = mount_host_config(
            &estate,
            &settings,
            PathBuf::from("mount/settings"),
            None,
            1_734_567_890_123,
        );
        assert_eq!(config.connection_secret.as_deref(), expected);
        assert_eq!(config.ownership, EstateHostOwnership::Host);
        assert!(config.launches_matrix_refresh);
        assert_eq!(config.launch_now_ms, 1_734_567_890_123);
        assert!(config.stats_store.is_none());
    }
}
