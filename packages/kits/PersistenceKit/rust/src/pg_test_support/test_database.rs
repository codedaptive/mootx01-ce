//! The per-test PostgreSQL database guard, `TestDatabase`: one fresh database
//! per live test, dropped in the background when the guard goes out of scope.
//!
//! On PostgreSQL one database is one estate (PERSISTENCEKIT_SPEC
//! I-9a): every open of a database reaches the same fixed `moot` schema, so
//! two tests that opened the same database would share tables. Each live test
//! therefore runs in a database of its own, named `moot_test_<pid>_<32 hex>`:
//! the creating process id, then a random UUID in simple (lower-case hex) form.
//!
//! The guard queues cleanup on one process-wide background dropper without
//! waiting. Eight workers process drops concurrently and reuse admin connections.
//! CREATE also reuses connections: SCRAM logins can be costly in a debug build.
//! The first create queues a sweep of dead-pid databases. That sweep queues a
//! best-effort DROP only for a pid confirmed dead by `kill(pid, 0)` failing with
//! `ESRCH`. Live or unqueryable pids and names without a pid are untouched.
//! Unix liveness probes use unsafe `libc::kill(pid, 0)` because signal zero
//! checks process availability without sending a signal.
//!
//! The server comes from `PERSISTENCEKIT_PG_URL`, decided by `pg_base_url`.
//! Only the database name in that URL is replaced; user, password, host, port
//! and the query string (`sslmode=...`) are kept, so the guard works against a
//! trust-auth scratch cluster and a password-auth one alike. The role in the
//! URL needs CREATEDB.
//!
//! The Swift twin is `PostgreSQLTestDatabase` in the
//! `PersistenceKitPostgreSQLTestSupport` product: `create(base:)` creates the
//! database, `drop(name:base:)` drops it, and `replacingDatabase(in:with:)`
//! rewrites the URL. Swift's `replacingDatabase` is public; the Rust rewrite
//! (`with_database`) is `pub(super)` in `test_database/connection_urls.rs`; only the
//! guard and its tests use it.
//! `TestDatabase::create_icu` is Rust-only test support: Swift builds its ICU
//! database inside its test.

use std::collections::HashMap;
use std::ops::Deref;
use std::sync::{Mutex, OnceLock};

use super::pg_base_url;

mod connection_urls;
mod database_cleanup;
mod drop;

use connection_urls::{connect, with_database};
use database_cleanup::{database_dropper, database_name};
#[cfg(test)]
use database_cleanup::{pid_confirmed_dead, run_drop_job};

/// A uniquely named database on the scratch server, queued for cleanup on `Drop`.
///
/// Derefs to its connection URL, so `&db` passes wherever a `&str`
/// connection string is expected.
pub struct TestDatabase {
    /// The base URL the database was created through; the drop connects here.
    base_url: String,
    /// `moot_test_<pid>_<32 hex>`; lower-case so it needs no quoting rules beyond
    /// the double quotes the DDL already uses.
    name: String,
    /// `base_url` with the database name replaced by `name`.
    url: String,
}

impl TestDatabase {
    /// A fresh database on the server named by `PERSISTENCEKIT_PG_URL`, or
    /// `None` when `pg_base_url` records a skip (the caller's test then
    /// returns). Panics when the URL is missing and the run requires a server.
    pub fn from_env(test: &str) -> Option<TestDatabase> {
        pg_base_url(test).map(|base| TestDatabase::create(&base))
    }

    /// Create `moot_test_<pid>_<random hex>` through `base_url`, queueing a
    /// dead-pid sweep on first use. Panics when the server refuses: a live run
    /// that cannot make its database is a failure, not a skip.
    pub fn create(base_url: &str) -> TestDatabase {
        Self::create_reporting_retry(base_url).0
    }

    /// Create an ICU-collated database so tests can distinguish locale ordering
    /// from byte ordering. ICU because the lane's cluster runs initdb
    /// --no-locale (C) and macOS libc UTF-8 collation is close to code-point
    /// order, so neither tells the two apart. The guard queues the usual
    /// cleanup on drop. Panics when the server refuses the database.
    pub fn create_icu(base_url: &str) -> TestDatabase {
        database_dropper(base_url);
        let name = database_name(std::process::id(), uuid::Uuid::new_v4());
        connect(base_url)
            .batch_execute(&format!("CREATE DATABASE \"{name}\" TEMPLATE template0 ENCODING 'UTF8' LOCALE_PROVIDER icu ICU_LOCALE 'en-US' LOCALE 'C'"))
            .unwrap_or_else(|e| panic!("CREATE DATABASE {name}: {e}"));
        let url = with_database(base_url, &name);
        TestDatabase { base_url: base_url.to_string(), name, url }
    }

    fn create_reporting_retry(base_url: &str) -> (TestDatabase, bool) {
        Self::create_named_reporting_retry(base_url, database_name(std::process::id(), uuid::Uuid::new_v4()))
    }

    fn create_named_reporting_retry(base_url: &str, name: String) -> (TestDatabase, bool) {
        database_dropper(base_url);
        static ADMIN_POOL: OnceLock<Mutex<HashMap<String, Vec<postgres::Client>>>> = OnceLock::new();
        let pool = ADMIN_POOL.get_or_init(|| Mutex::new(HashMap::new()));
        let pooled = pool.lock().unwrap().get_mut(base_url).and_then(Vec::pop);
        let reused = pooled.is_some();
        let mut admin = pooled.unwrap_or_else(|| connect(base_url));
        let create = format!("CREATE DATABASE \"{name}\"");
        let mut retried = false;
        if let Err(e) = admin.batch_execute(&create) {
            if !reused {
                panic!("CREATE DATABASE {name}: {e}");
            }
            drop(admin);
            admin = connect(base_url);
            admin.batch_execute(&create)
                .unwrap_or_else(|e| panic!("CREATE DATABASE {name}: {e}"));
            retried = true;
        }
        {
            // Bound idle connections without serialising concurrent CREATEs.
            let mut idle = pool.lock().unwrap();
            let clients = idle.entry(base_url.to_string()).or_default();
            if clients.len() < 4 {
                clients.push(admin);
            }
        }
        let url = with_database(base_url, &name);
        (TestDatabase { base_url: base_url.to_string(), name, url }, retried)
    }

    /// The database's connection URL.
    pub fn url(&self) -> &str {
        &self.url
    }

    /// The database's name, `moot_test_<pid>_<32 hex>`.
    pub fn name(&self) -> &str {
        &self.name
    }
}

impl Deref for TestDatabase {
    type Target = str;
    fn deref(&self) -> &str {
        &self.url
    }
}

#[cfg(test)]
#[path = "test_database_tests.rs"]
mod tests;
