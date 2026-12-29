//! The recall effort and candidate pick server settings (`recall_settings.rs`):
//! the two preferences rows read unset when absent, read every value and
//! refuse an unknown value with a typed error; the coordinator's set persists
//! to the estate's preferences table and reads back, a fresh install (a
//! restart) reads it, a refused row installs unset and blocks the other row's
//! set without writing; no installed estate refuses a set;
//! each level's limits, the manifest replacing a value and the 512 ceiling;
//! the BM25 list cap per level and its cut in the fetch; both picks on the
//! shared cross-port pool fixture; an applied rerank runs the level's limits
//! and reports the level and the pick. Swift twin: RecallSettingsTests.swift,
//! CrossEncoderPoolPickTests.swift and RecallEffortDirectorTests.swift.

mod bm25_cap;
mod director;
mod persistence;
mod picks;
mod rows;
mod span_pool;
mod support;
