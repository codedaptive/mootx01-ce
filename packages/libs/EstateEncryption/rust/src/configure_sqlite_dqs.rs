//! Disables double-quoted string literals on a new connection, with its test-only override.

use rusqlite::Connection;

/// Both options are connection-local, so no successful open may bypass this pair.
pub(crate) fn configure_sqlite_dqs(connection: &Connection) -> rusqlite::Result<()> {
    use rusqlite::config::DbConfig::{SQLITE_DBCONFIG_DQS_DDL, SQLITE_DBCONFIG_DQS_DML};

    for config in [SQLITE_DBCONFIG_DQS_DML, SQLITE_DBCONFIG_DQS_DDL] {
        #[cfg(test)]
        let effective = SQLITE_DQS_CONFIG_OVERRIDE.with(|cell| match cell.borrow().as_ref() {
            Some(configure) => configure(connection, config),
            None => connection.set_db_config(config, false),
        })?;
        #[cfg(not(test))]
        let effective = connection.set_db_config(config, false)?;
        // rusqlite checks SQLite's return code; its bool is the resulting setting,
        // not a success flag. A successful call that leaves DQS enabled must fail closed.
        if effective {
            return Err(rusqlite::Error::SqliteFailure(
                rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_ERROR),
                Some(format!("SQLite left {config:?} enabled")),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
type SqliteDqsConfigOverride =
    dyn Fn(&Connection, rusqlite::config::DbConfig) -> rusqlite::Result<bool>;

#[cfg(test)]
thread_local! {
    /// Overrides only a newly opened connection's DQS calls, never process initialization.
    pub(crate) static SQLITE_DQS_CONFIG_OVERRIDE: std::cell::RefCell<Option<Box<SqliteDqsConfigOverride>>> =
        const { std::cell::RefCell::new(None) };
}
