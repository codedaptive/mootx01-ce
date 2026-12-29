use aria_mcp::estate_posture::EstatePosture;
use aria_mcp::estate_registry::FROZEN_SQLITE_FIRST_RUN_REFUSED;
use std::path::Path;

/// Refuse a frozen serve whose SQLite estate at `database` is not a regular
/// file of at least one byte: absent, empty, a directory or another non-file.
/// `main` calls it on the selected record's `database_path()` after the
/// read-only catalog open and before `EstateOpenPosture::resolve_with_key_origin`,
/// which creates the estate directory and mints a key and its
/// `.mootx01-key-backup` for a registered estate EstateEncryption reads as new
/// (`Absent`, as a directory is, or `Empty`); `main` prints the returned line
/// bare and exits 1. A live posture is never refused here.
///
/// This is caller logic, not a resolver rule. GLK's
/// `EstateOpenPosture::resolve_with_key_origin` provisions a registered
/// estate it reads as new (creates the estate directory, mints the key and
/// its backup) and has no frozen check, so a frozen serve must never ask it to
/// provision; this guard is what keeps it from doing so. GLK has registered the
/// owning fix as `glk-resolver-frozen-no-write`; once that lands, this guard
/// can be reviewed against the resolver's own frozen behaviour.
///
/// The returned line is AriaMcpKit's `FROZEN_SQLITE_FIRST_RUN_REFUSED`, the
/// text the registry's own frozen SQLite open refuses with, from `sqlite_estate_absent`
/// (`estate_registry.rs:1180`, `lstat`: absent or zero-length; a directory or link then
/// fails at GLK's `sqlite_file`, `:1223`); this test refuses any non-regular file too. Swift's
/// `AriaMCPMain.holdsEstate` agrees on absent and zero-length files; unreadable
/// metadata is refused here, but Swift admits it to its format check.
pub(crate) fn frozen_missing_estate_refusal(posture: EstatePosture, database: &Path) -> Option<&'static str> {
    // A directory's length is not zero (APFS reports 64), so `is_file` is tested too.
    let estate_exists = std::fs::metadata(database).is_ok_and(|metadata| metadata.is_file() && metadata.len() > 0);
    if posture.is_frozen() && !estate_exists {
        Some(FROZEN_SQLITE_FIRST_RUN_REFUSED)
    } else {
        None
    }
}

#[cfg(test)]
#[path = "frozen_missing_estate_refusal/frozen_missing_estate_refusal_tests.rs"]
mod frozen_missing_estate_tests;
