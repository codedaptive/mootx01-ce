//! Declared-reads gates for `WingLexiconStore` (request s197-declared-reads, C5; rulings
//! S-197, S-220 R2).
//!
//! A table is "declared on an instance" when a declaration naming it was registered on
//! that Storage instance through `open`, `migrate` or `open_existing`. PersistenceKit push 2
//! refuses a row read or write on a table not declared on the instance. GeniusLocusKit
//! creates the payload table `corpus_wing_lexicon_payload`; the store declares it on its
//! own storage instance (`open_existing(&payload_schema_declaration())`, once per store)
//! before it reads or writes a payload row, and reports a refusal as its typed
//! `WingLexiconError::Unavailable`.
//!
//!   C5a A store over a FRESH instance wrapped in the test-only `RefusingStorage`, with the
//!       counts, references and basis tables declared but not the payload table, returns
//!       the neighbours a rebuild wrote.
//!   C5b A store over an instance with no payload table returns `Unavailable`, not a raw
//!       storage error.
//!
//! Storage: on-disk SQLite in a scratch directory, the backend production uses.

mod payload_declaration;
mod refusing_row_store;
mod refusing_storage;
mod support;
