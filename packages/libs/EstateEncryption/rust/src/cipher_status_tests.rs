//! The cipher-active check after keying, and the keying error codes
//! (ruling R-245; test vectors V1 to V10,
//! labelled in this header; the rules are SPEC § 5.0, § 5.1 step 8, § 6 and § 7).
//!
//! These are the R-14 twins of the Swift port's `CipherStatusCheckTests` and
//! `CipherKeyingFailureTests`. Each test is named the snake_case form of its Swift
//! name, so the two ports pair one for one. The vector id stays in the doc comment of
//! each test on both sides. This is a unit module, not an integration test, because it
//! reaches the `pub(crate)` decision helper and the `#[cfg(test)]` override seam. It is
//! not gated behind a feature, so it runs in the default and `harness-keyfile` lanes.
//! The implementation provides these symbols:
//!
//! - `MigrationError::CipherInactive { schema: String }`. `Display`, with S the schema
//!   passed through `escaped_for_display`:
//!   `the cipher is not active on schema S after keying: PRAGMA cipher_status did not
//!   return 1, so a write would be plaintext; the open was refused before any write`
//!   (one line, no key byte).
//! - `pub fn require_cipher_active(conn: &Connection, schema: &str) -> MigrationResult<()>`:
//!   reads `PRAGMA <schema as an identifier>.cipher_status;` and passes only when the first
//!   column of the first row is exactly the text `1`. Reads only. In a test build the seam
//!   is read first, and when it is set the query is skipped and the seam decides.
//! - `pub(crate) fn check_cipher_status(status: Option<&str>, schema: &str) -> MigrationResult<()>`:
//!   the pure decision. `None` is no row or NULL.
//! - `#[cfg(test)] pub(crate) fn with_cipher_status_override<T>(status: Option<String>,
//!   body: impl FnOnce() -> T) -> T`: stores `status` in a thread-local
//!   `RefCell<Option<Option<String>>>` while `body` runs, and restores the previous value when
//!   `body` returns or unwinds (a drop guard), exactly like `with_linked_engine_override`.
//! - `open_raw` calls `require_cipher_active(&conn, "main")?` right after `PRAGMA key`
//!   succeeds, and `export_encrypted_copy` calls `require_cipher_active(&conn, "encrypted")?`
//!   right after the ATTACH and before `sqlcipher_export`.
//! - The `PRAGMA key` failure in `open_raw` is
//!   `Sqlite { step: "keying", detail: "<sqlite message>; rc=<primary> extended=<extended>" }`
//!   with primary = extended & 0xff.
//! - `pub(crate) fn sqlite_initialize_result() -> i32` over the `OnceLock<i32>`
//!   `SQLITE_INITIALIZE_RESULT` (SPEC § 5.0): V9 and V10 read the first and then check
//!   that the second is set before they register their auto extension.
//!
//! Every test works in its own temp directory and never touches a real estate path.

mod support;

mod call_sites;
mod decision;
mod keying_error_codes;
mod live_check;
