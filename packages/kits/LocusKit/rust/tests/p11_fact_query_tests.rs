//! P11 public canonical-fact enumeration over current and superseded sources.
//!
//! The tests live under `p11_fact_query_tests/`; the seeded estate and the query builder are
//! in `support.rs`.

mod support;
mod birthday_query;
mod assertion_and_history;
mod fact_cursor;
mod expunge_purge;
mod legacy_filters;
mod event_window;
