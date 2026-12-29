// Reads the SQLite file-header reserved-bytes-per-page field.

use std::fs;
use std::path::Path;

/// Read the SQLite 3 file-header reserved-bytes-per-page field (byte 20).
///
/// Returns 0 when the file is absent, too short, or unreadable — treating
/// any unreadable estate as already-normalized. A downstream VACUUM will
/// surface the real error when the maintenance scheduler runs.
pub(super) fn read_reserve_bytes(path: &Path) -> i32 {
    let data = match fs::read(path) {
        Ok(d) => d,
        Err(_) => return 0,
    };
    if data.len() < 100 {
        // File too short to be a valid SQLite database — treat as reserve=0.
        return 0;
    }
    // SQLite file format 3 §1.3.8: offset 20 = "Reserved space per page."
    // Apple's SEE-provisioned sqlite3 sets this to 12 for per-page IVs.
    data[20] as i32
}
