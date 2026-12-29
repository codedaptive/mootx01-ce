//! Binary gates for the encryption-pending notice. A registered plaintext
//! estate with a `db.key` beside it reports `encryption pending: run mootx01
//! upgrade` where its open is reported: `db list` and `db open` on stdout, and
//! `drain` and `dream` on stderr. Without the key nothing is reported. `db list`
//! is read-only: the scratch tree, which holds the estate, its key and the
//! install-key backup location, is byte-identical before and after it.
//!
//! `serve` runs until it is stopped, so its notice is pinned at the seam it goes
//! through (`commands::pending_notice_line`, unit-tested in `commands/pending_notice_line_tests.rs`)
//! and by a source-shape test in `commands/serve/tests/source_shape.rs`, not here.
//!
//! The restored-key notices are pinned in `restored_key_db_create` and
//! `restored_key_install`: `db create` on
//! stderr for a missing key, and `install` on stderr through its stale-plaintext
//! replacement for a missing or wrong-length key. A wrong-length `db.key` is repaired
//! from its backup; create refuses an existing directory and cannot reach that outcome.
//! An unreadable `db.key` (mode 0000) is refused, not repaired (R-237); the refusal
//! gates in `install_refusals` require `install` to stop before replacing the stale declaration.
//!
//! The pieces live in `encryption_pending_notice/`: shared setup in `scratch`,
//! `estate_setup`, `install_run`, `install_refusal_setup` and `notices`, the gates in the rest.

#![cfg(unix)]

mod db_notices;
mod drain_dream_notices;
mod estate_setup;
mod install_refusal_setup;
mod install_refusals;
mod install_run;
mod notices;
mod repair_fails_closed;
mod repair_plaintext_declaration;
mod repair_to_encrypted;
mod restored_key_db_create;
mod restored_key_install;
mod scratch;
mod upgrade_absent_gates;
