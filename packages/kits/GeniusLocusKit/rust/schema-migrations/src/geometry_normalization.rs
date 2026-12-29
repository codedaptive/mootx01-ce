//! Geometry normalization capsule.
//!
//! Detects and corrects nonzero SQLite per-page reserved-bytes (file header
//! byte 20 ≠ 0) on plaintext estates. Must run before any capsule that calls
//! VACUUM — VACUUM fails on estates with foreign geometry because SQLCipher's
//! `attachFunc` calls `sqlcipherCodecAttach(nKey=0)` for any keyless ATTACH
//! when the main database has nonzero reserve, failing with SQLITE_ERROR.
//!
//! # Repair sequence
//!
//! `ATTACH ... KEY ''` from the source connection does not bypass the SQLCipher
//! heuristic: the condition `!zKey || nKey == 0` is still true, since nKey is 0
//! for an empty string. The repair therefore uses the inverse connection order:
//!
//!   1. WAL checkpoint (TRUNCATE) via a short-lived source connection — close
//!      the source connection before opening the destination.
//!   2. (unix) Pre-create the sibling at mode 0600 so it is never briefly
//!      world-readable. SQLITE_OPEN_CREATE on an existing zero-length file
//!      is a no-op for file creation; SQLite opens it normally.
//!   3. Open the DESTINATION as the main connection (fresh file, reserve=0).
//!   4. ATTACH the source to the destination — the heuristic checks
//!      `db->aDb[0].reserve` (the DESTINATION's reserve = 0), so the condition
//!      `> 0` is false and the heuristic does not fire.
//!   5. Replay schema DDL and copy table data with INSERT ... SELECT.
//!      Writing into the destination produces pages with reserve=0.
//!   6. DETACH source.
//!   7. Verify destination header byte 20 == 0.
//!   8. Close destination connection (must precede rename on Windows).
//!   9. Atomic `rename()` — replace the original with the destination.
//!      (unix) Set mode 0600 on the canonical path and any pre-existing
//!      -wal/-shm sidecars.
//!  10. Remove stale -wal/-shm sidecars from the original path.
//!
//! Key-backed (whole-file encrypted) estates are skipped automatically:
//! a `db.key` sibling file ([`persistence_kit::INSTALL_KEY_FILE`]) marks an
//! estate as key-backed. Normalizing it would corrupt SQLCipher's per-page IV
//! structure, which lives in the reserved bytes we would otherwise zero out.
mod copy_schema_and_data;
mod geometry_normalization_error;
mod geometry_normalization_report;
mod read_reserve_bytes;
mod run_geometry_normalization;
#[cfg(test)]
mod run_geometry_normalization_tests;
#[cfg(test)]
mod test_hook;

pub use geometry_normalization_error::GeometryNormalizationError;
pub use geometry_normalization_report::GeometryNormalizationReport;
pub use run_geometry_normalization::run_geometry_normalization;
