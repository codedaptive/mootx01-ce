//! Persistence integration tests — SQLite and PostgreSQL estate backends.
//!
//! Tests the SQLite-backed and PostgreSQL-backed `EstateRegistry` constructors
//! and the persistence round-trip at the dispatch layer. These tests are
//! isolated from the dispatch suite (tests/dispatch_tests.rs).
//!
//! # PostgreSQL tests
//!
//! `new_postgres` and `register_postgres` require a live PostgreSQL server
//! because `DrawerStoreCore::new` initializes the estate manifest on first open.
//! Both PostgreSQL tests carry `#[ignore]`, so a default run reports them
//! ignored. An explicit `--ignored` run needs `PERSISTENCEKIT_PG_URL` and fails
//! without it.
//!
//! # Isolation
//!
//! SQLite tests create uniquely-named databases inside a `ScratchDir` under
//! `std::env::temp_dir()` and remove those directories on completion, pass or fail.
//! No `tempfile` crate is needed — the guard is the in-repo `scratch` module.
//!
//! Each child sets the catalog configuration override, whose process fallback is
//! read by every registry constructor on unrelated threads.
//!
//! # Round-trip shape
//!
//! The critical persistence invariant: a memory filed through the dispatch
//! layer survives a registry drop and is recoverable by a second registry
//! opened at the same path. This exercises the full WAL flush path
//! (moot_file_memory → SQLite write → process-level drop → reopen → moot_memory_search).
//!
//! The tests live in `persistence_tests/`; `support.rs` holds the `args!`
//! argument-map macro and the per-estate scratch SQLite path.

#[macro_use]
mod support;
mod sqlite_registry;
mod round_trip;
mod postgres_registry;
