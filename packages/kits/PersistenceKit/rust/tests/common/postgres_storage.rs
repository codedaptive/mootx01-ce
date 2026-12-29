use persistence_kit::{BackendConfiguration, EstateConfiguration, PostgresStorage};
use uuid::Uuid;

use super::TestDatabase;

pub fn postgres_storage(database: &TestDatabase) -> PostgresStorage {
    let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Postgresql {
        connection_string: database.url().to_string(),
        pool_size: 1,
        connection_timeout_secs: 5.0,
        idle_timeout_secs: 30.0,
    });
    PostgresStorage::new(config).expect("connect postgres")
}
