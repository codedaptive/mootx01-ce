//! `postgres_storage_configuration`: the `PostgresStorage` configuration for a connection string.

use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};
use uuid::Uuid;

/// The `PostgresStorage` configuration for `conn_str`, with the DrawerStore's
/// pool defaults. The classification and the recall wiring both build their
/// storage from it, on the identical connection string the store opens, which
/// is the identity a new-database token carries.
pub(super) fn postgres_storage_configuration(conn_str: &str) -> EstateConfiguration {
    EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Postgresql {
            connection_string: conn_str.to_string(),
            pool_size: 10,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 300.0,
        },
    )
}
