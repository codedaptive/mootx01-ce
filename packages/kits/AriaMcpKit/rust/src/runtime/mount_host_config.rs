use super::connection_secret_of::connection_secret_of;
use crate::estate_host::{EstateHostConfig, EstateHostOwnership, EstatePidMarker};
use crate::server::RuntimeEstate;
use moot_product_identity::settings::ProductSettings;
use std::path::PathBuf;

pub(super) fn mount_host_config(
    estate: &RuntimeEstate,
    settings: &ProductSettings,
    settings_directory: PathBuf,
    marker: Option<EstatePidMarker>,
    now_ms: i64,
) -> EstateHostConfig {
    EstateHostConfig {
        marker,
        connection_secret: connection_secret_of(estate),
        launches_matrix_refresh: true,
        ..EstateHostConfig::from_settings(
            EstateHostOwnership::Host,
            settings,
            Some(settings_directory),
            now_ms,
        )
    }
}
