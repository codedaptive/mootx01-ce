use super::*;

pub(super) fn open_postgres_estate(connection_string: &str) -> Result<persistence_kit::postgres::PostgresStorage, StepCause> {
    use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};
    persistence_kit::postgres::PostgresStorage::new(EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::Postgresql {
            connection_string: connection_string.to_string(),
            pool_size: 1,
            connection_timeout_secs: 10.0,
            idle_timeout_secs: 60.0,
        },
    )).map_err(StepCause::owner_display)
}
