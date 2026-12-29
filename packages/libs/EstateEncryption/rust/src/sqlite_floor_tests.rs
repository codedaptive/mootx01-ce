//! The SQLite floor and the cipher check, and their wiring into migrate, export and verify
//! (encrypted-format-gate, vectors F1 to F9).
//!
//! These carry the same names and messages as the Swift port's `EstateEncryptionMigrator`
//! checks. This is a unit module, not an integration test, because it reaches the
//! `pub(crate)` checks and the `#[cfg(test)]` override seam. The implementation
//! provides these symbols:
//!
//! - `pub const SQLITE_VERSION_FLOOR: i32 = 3_053_001;` at the crate root.
//! - `MigrationError::SqliteVersionBelowFloor { linked: i32, floor: i32 }` and the unit
//!   variant `MigrationError::CipherNotLinked`, both with the Display text the contract pins.
//! - `pub(crate) fn check_sqlite_version(linked: i32, floor: i32) -> MigrationResult<()>`.
//! - `pub(crate) fn check_cipher_linked(cipher_version: Option<&str>) -> MigrationResult<()>`.
//! - `pub(crate) fn check_linked_engine() -> MigrationResult<()>`: the version check first,
//!   then the cipher check. Each reads the seam when one is set, and otherwise reads
//!   `rusqlite::version_number()` and `PRAGMA cipher_version` on an in-memory connection
//!   opened through `sqlite_open_v2`, whose initialization refusal propagates unchanged.
//! - `#[cfg(test)] #[derive(Debug, Clone, PartialEq, Eq)] pub(crate) struct LinkedEngine
//!   { pub(crate) version_number: i32, pub(crate) cipher_version: Option<String> }`.
//! - `#[cfg(test)] pub(crate) fn with_linked_engine_override<T>(engine: LinkedEngine,
//!   body: impl FnOnce() -> T) -> T`: stores `engine` in a thread-local
//!   `RefCell<Option<LinkedEngine>>` while `body` runs, and restores the previous value when
//!   `body` returns or unwinds (a drop guard). No override may outlive its call.
//!
//! The wiring vectors (F7 to F9) assert that `migrate`, `export_encrypted_copy` and
//! `verify_encrypted_copy` each refuse before they touch any file or query the daemon.

mod engine_checks;
mod entry_point_wiring;
