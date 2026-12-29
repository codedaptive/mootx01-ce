//! The SQLite version gate and the dotted form of a version number.

use crate::{MigrationError, MigrationResult};

/// Formats a `SQLITE_VERSION_NUMBER` as `major.minor.patch` for the Display text.
/// The integer division is SQLite's own encoding: `3053001` is `3.53.1`.
pub(crate) fn dotted_version(n: i32) -> String {
    format!("{}.{}.{}", n / 1_000_000, (n / 1_000) % 1_000, n % 1_000)
}

/// Refuses a linked SQLite below `floor`. Equal passes, because the floor is a
/// supported version. The error carries both numbers so the caller can print them.
/// Nothing is read or written on refusal.
pub(crate) fn check_sqlite_version(linked: i32, floor: i32) -> MigrationResult<()> {
    if linked < floor {
        return Err(MigrationError::SqliteVersionBelowFloor { linked, floor });
    }
    Ok(())
}
