//! `BackendConfiguration`: which backend an estate opens, and its connection settings.

#[derive(Clone)]
pub enum BackendConfiguration {
    InMemory,
    /// SQLite backend (sqlite.rs) — WAL-mode rusqlite over a
    /// filesystem path; the durable backend behind SqliteDrawerStore
    /// and the servers' SQLite estates.
    Sqlite {
        path: String,
        busy_timeout_secs: f64,
    },
    /// PostgreSQL backend (postgres.rs) — synchronous postgres
    /// crate, one client per estate; conformance verified against a
    /// live server via PERSISTENCEKIT_PG_URL.
    Postgresql {
        connection_string: String,
        pool_size: usize,
        connection_timeout_secs: f64,
        idle_timeout_secs: f64,
    },
}
