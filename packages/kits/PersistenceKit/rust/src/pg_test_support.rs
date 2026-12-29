//! Test-only PostgreSQL support (R-259 item 4, S-168), exported so other kits'
//! Rust live-PG tests use PersistenceKit's one rule rather than copying it.
//! It exports two things: the required switch (`pg_base_url` and the pure
//! `required_switch_decision`) and the fresh-database guard
//! `TestDatabase`, which gives each live test a database of its own and drops
//! it afterwards. Enable `pg-test-support` only from [dev-dependencies]; builds without debug
//! assertions reject the feature.
//!
//! A non-empty URL runs regardless of the required flag. An unset or empty URL
//! fails only when `POSTGRES_TEST_REQUIRED` is exactly "1"; otherwise the URL
//! helper prints a skip line and returns `None`. The caller returns, and cargo
//! counts that Rust skip as passed: only the printed skip line records it.
//! `POSTGRES_TEST_REQUIRED=1` turns a missing URL into a failure.
//!
//! The Swift twin is `PostgreSQLTestDatabase.requiredSwitchDecision(url:required:)`
//! and `PostgreSQLTestDatabase.RequiredSwitchDecision` in the
//! `PersistenceKitPostgreSQLTestSupport` product. Swift reads `POSTGRES_TEST_URL`;
//! Rust reads `PERSISTENCEKIT_PG_URL`. Both read `POSTGRES_TEST_REQUIRED`.

mod test_database;

pub use test_database::TestDatabase;

mod pg_base_url;
mod pg_required_env;
mod pg_url_env;
mod required_switch_decision;
mod required_switch_decision_fn;

pub use pg_base_url::pg_base_url;
pub use pg_required_env::PG_REQUIRED_ENV;
pub use pg_url_env::PG_URL_ENV;
pub use required_switch_decision::RequiredSwitchDecision;
pub use required_switch_decision_fn::required_switch_decision;
