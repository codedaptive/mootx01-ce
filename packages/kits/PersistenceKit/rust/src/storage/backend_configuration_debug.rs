use super::BackendConfiguration;
use crate::postgres_redaction::postgres_configuration_host;

impl std::fmt::Debug for BackendConfiguration {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BackendConfiguration::InMemory => f.write_str("InMemory"),
            BackendConfiguration::Sqlite { path, busy_timeout_secs } => f
                .debug_struct("Sqlite")
                .field("path", path)
                .field("busy_timeout_secs", busy_timeout_secs)
                .finish(),
            BackendConfiguration::Postgresql {
                connection_string,
                pool_size,
                connection_timeout_secs,
                idle_timeout_secs,
            } => f
                .debug_struct("Postgresql")
                .field("host", &postgres_configuration_host(connection_string))
                .field("pool_size", pool_size)
                .field("connection_timeout_secs", connection_timeout_secs)
                .field("idle_timeout_secs", idle_timeout_secs)
                .finish(),
        }
    }
}

#[cfg(test)]
#[path = "backend_configuration_debug_tests.rs"]
mod tests;
