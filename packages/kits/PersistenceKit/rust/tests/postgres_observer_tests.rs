//! PostgreSQL observer parity (pk-observer-pg-parity): the change stream for row,
//! blob and dataset writes, through the public storage surface.
//!
//! Live only when PERSISTENCEKIT_PG_URL names a scratch server. Without it each
//! test prints its skip line (`common::pg_base_url`) and returns without asserting,
//! or fails when POSTGRES_TEST_REQUIRED is "1".
//! No sleeps: every wait for a change that must arrive is a bounded
//! `recv_timeout`. A negative check ("not delivered") runs only after the write
//! it covers has returned, because a write that has returned has already emitted
//! whatever it will emit.

mod support;
mod support_no_key;
mod support_no_key_case;
mod support_row_id;
mod support_row_id_case;

mod blob_and_subscribe;
mod dataset;
mod delivery;
mod undeclared_tables;
