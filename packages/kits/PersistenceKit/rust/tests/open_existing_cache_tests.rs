//! `open_existing` evicts the storage's present-read cache on success and on
//! failure, on SQLite and PostgreSQL, as `open` does on that backend.
//!
//! A row read before the registration is decoded without a declaration, and a
//! read after `open_existing` decodes by the declared types, so a hot-tier
//! entry that survived the registration would answer with the old decoding or
//! the old data. The cache probe is crate-private, so warmth is shown through
//! the public API: a second instance with caching off rewrites the row, and a
//! read through the warm instance that still answers the old value comes from
//! the hot tier. No sleeps and no polls: the foreign write is made through a
//! different instance than the warm one, and the warm instance's change
//! invalidator never sees it.
//!
//! SQLite: a raw `legacy(id TEXT, made TEXT)` holds an ISO-8601 timestamp in
//! `made`. Read before registration, `made` is text (decoded by storage class);
//! declared as a timestamp it is a `Timestamp`, so the decodings differ.
//!
//! PostgreSQL: an undeclared PostgreSQL read decodes every column as BIGINT, so
//! a table with a UUID key (the only key shape the cache serves) cannot be read,
//! and so cannot be cached, before it is registered. The decoding that differs is
//! therefore between two registrations of one `legacy(id UUID, n BIGINT)`: `n`
//! declared as an integer first, then as a bitmap (the same BIGINT column).
//! `open_existing` replaces the first registration, and the cached `Int` entry
//! must not answer once the declaration is a `Bitmap`.
//!
//! PostgreSQL cases run only when PERSISTENCEKIT_PG_URL names a scratch server.
//! Without it each test returns at once and passes, or fails when
//! POSTGRES_TEST_REQUIRED is "1" (`common::pg_base_url`).

mod support;
mod support_sqlite;
mod support_pg;
mod sqlite;
mod postgres;
