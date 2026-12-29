//! The opening contract on a reopened estate (S-197, S-205 item 5, S-220,
//! S-221 R3, SPEC B-17): every GLK read or write on an estate that already
//! exists on disk goes through a declaration registered on that storage
//! instance first, with no DDL and no write.
//!
//! Each gate writes the estate with one SQLite instance, then reads it through
//! a NEW instance wrapped in `UndeclaredTableRefusingStorage`, which refuses a
//! row operation on any table no `open`, `migrate` or `open_existing` on that
//! instance declared (S-197's rule, emulated in this zone, S-220). A gate on
//! the writing instance would pass by accident: declarations are per instance.
//!
//!   stamp    the format stamp of a reopened estate is read through a
//!            declaration (`glk_estate_format.updated_at` decodes as a timestamp
//!            on a fresh instance), and every B-17 outcome holds under the
//!            refusal.
//!   prefs    a reopened estate's preferences read their stored values, through
//!            the table and through the coordinator, not defaults.
//!   kinds    a reopened LocusOnly and CorpusOnly estate has every GLK-owned
//!            source-store table declared after open.
//!   LocusKit for every kind, open alone declares the format and derivation
//!            tables GLK's acceptance source reads for LocusKit.
//!   frozen   a frozen read-only GLK open registers each component of a current
//!            estate with `open_existing`, as Swift's frozen wiring does, and
//!            reads no component table undeclared.
//!
//! The post-prepare passes and the 1.13 -> 1.14 capsule are gated in the
//! migrations crate: rust/schema-migrations/tests/reopen_post_prepare_tests.rs.
//! Swift twin: Tests/GeniusLocusKitTests/ReopenDeclaredReadsTests.swift.

mod declarations;
mod format_table;
mod preferences;
mod stamp;
mod support;
