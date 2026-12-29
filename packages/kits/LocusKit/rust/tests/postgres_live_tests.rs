//! LocusKit on PostgreSQL, live. Cases the SQLite lanes cannot show:
//!
//! - The container fingerprint's OR and AND updates from two storages on one
//!   estate (two connection pools, as two processes hold them): every bit two
//!   concurrent writers fold in survives (LOCUSKIT_SPEC B-7b). On PostgreSQL
//!   a read-then-write outside a transaction loses the other writer's bit.
//! - Wing- and room-scoped reads on a `PostgresDrawerStore` return their rows.
//!   They resolve drawer node names through `resolve_node_names`, which
//!   `PostgresDrawerStore` forwards to its core (LOCUSKIT_SPEC
//!   § DRAWER_STORE_FORWARDING); the trait default answers with no names, and
//!   the scoped reads then come back empty.
//!
//! - A node tree in the spelling Swift writes (uppercase TEXT) is found by every
//!   Rust lookup (`crate::support::swift_spelled_tree`): an id lookup matches both
//!   stored spellings, as text parameters (LOCUSKIT_SPEC § ID binding).
//!
//! - A `PostgresDrawerStore` reopened from the same connection string is the
//!   same estate: the manifest `estate_uuid` and a captured drawer read back
//!   unchanged. PostgreSQL does not read `EstateConfiguration::estate_id`; one
//!   database is one estate (R-10).
//!
//! The five existing cases (`live_concurrent_or_in_keeps_every_bit` through
//! `live_reopened_store_is_the_same_estate`) are optional. Each runs only when
//! PERSISTENCEKIT_PG_URL names a scratch server; without it the case returns
//! early and passes, so only the live log proves they ran.
//!
//! `live_upgrade_marks_source_less_whole_floors_once`, in `postgres_live_tests/upgrade_mark.rs`,
//! runs whenever PERSISTENCEKIT_PG_URL is non-empty. Without a URL, it panics
//! only when POSTGRES_TEST_REQUIRED is exactly "1"; otherwise it records a skip
//! stating that the live upgrade was not proven.
//!
//! Every case opens the one database that URL names, whose tables sit in
//! PersistenceKit's fixed schema `moot`, so the cases share one estate and
//! none assumes it starts empty. Every case that appends audit events (the
//! three that capture drawers, directly or through `crate::support::swift_spelled_tree`,
//! and the live upgrade case) holds `crate::serial::global_lock()` for its
//! whole body, so the live upgrade case's count of the shared audit log sees
//! only its own writes. The two fingerprint-store cases write no audit events
//! and take no lock.
//!
//! The tests live under `postgres_live_tests/`, one file per case or pair of
//! cases; `support.rs` holds the URL guard, the required-switch decision and the
//! capture frame they share.

mod support;
mod fingerprint_concurrency;
mod scoped_reads;
mod swift_spelled_tree;
mod reopened_store;
mod required_switch;
mod upgrade_mark;
