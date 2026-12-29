use std::process::Command;
use persistence_kit::sqlite::SqliteStorage;
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};
use persistence_kit::PostgresStorage;
use uuid::Uuid;

pub(crate) fn sqlite(path: &str) -> SqliteStorage {
    SqliteStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite {
        path: path.into(), busy_timeout_secs: 5.0,
    })).expect("SQLite fixture storage")
}

pub(crate) fn postgres(url: &str) -> PostgresStorage {
    PostgresStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Postgresql {
        connection_string: url.into(), pool_size: 2,
        connection_timeout_secs: 5.0, idle_timeout_secs: 30.0,
    })).expect("PostgreSQL fixture storage")
}

pub(crate) fn pg_strings(url: &str, sql: &str) -> Vec<String> {
    let output = Command::new("psql")
        .args(["--dbname", url, "-X", "-q", "-A", "-t", "-v", "ON_ERROR_STOP=1", "-c", sql])
        .output().expect("psql from the PostgreSQL fixture must be available");
    assert!(output.status.success(), "psql catalog/fixture SQL failed: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).expect("UTF-8 catalog output")
        .lines().map(str::to_owned).collect()
}
