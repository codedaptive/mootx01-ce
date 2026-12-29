// postgres_dataset_store.rs — Rust integration tests for dataset storage on PostgreSQL.
//
// Every test decides through `common::pg_base_url`: without
// PERSISTENCEKIT_PG_URL it records a skip line and returns, unless
// POSTGRES_TEST_REQUIRED is "1", in which case it fails.
//
// The gate:
//   fn pg_test_url(test) -> Option<TestDatabase>
//   returns a database of the test's own on the PERSISTENCEKIT_PG_URL
//   server (dropped when the test ends) when the variable is set and
//   non-empty, None after the helper's skip line otherwise. On PostgreSQL
//   one database is one estate, so a per-test database is what keeps the
//   tests apart.
//
// Tests exercise:
//   - round-trip create / append / query / drop (synthetic PK)
//   - declared PK with pre-sort
//   - identifier rejection for SQL-injection names
//   - C-collation byte-order TEXT ordering (Z < a < É by byte value)
//   - f64 wire rule for column_stats on FLOAT columns
//   - predicate filtering and column projection

mod support;

mod ordering_and_stats;
mod queries;
mod round_trip_and_identifiers;
mod schema_recovery;
