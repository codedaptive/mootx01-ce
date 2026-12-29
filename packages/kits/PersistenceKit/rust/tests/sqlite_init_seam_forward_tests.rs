//! The PK test surface over EstateEncryption's sqlite initialization-refusal seam
//! (R-261, R-272), driven through the real `persistence_kit::sqlite_open_v2`.
//!
//! `persistence_kit::test_support` re-exports `SqliteInitializeOverride` and
//! `with_sqlite_initialize_override` when the `test-support` feature is on, and that
//! feature forwards EstateEncryption's `test-init-seam` feature. A kit above PK
//! reaches the seam through PK and needs no EstateEncryption import for it. This
//! suite (this root and its files under `sqlite_init_seam_forward_tests/`) names no
//! EstateEncryption path. The whole suite is gated on `test-support`,
//! so a feature-off build of this test program (`make test-one-no-features`)
//! compiles without it.
//!
//! The seam replaces the refusal decision only. `sqlite_open_v2` still reads the
//! process's recorded `sqlite3_initialize` result first, and the override is
//! thread-local, so a thread spawned inside a scope does not see it. Behavioral
//! vectors 1–6, with 4b (a panic inside a single scope) and 5b (a panicking inner
//! scope inside a live outer scope), drive real `persistence_kit::sqlite_open_v2`
//! calls; vector 7 is a static source-import architecture check.

#![cfg(feature = "test-support")]

mod support;

mod routed_open;
mod scope;
mod source_import;
