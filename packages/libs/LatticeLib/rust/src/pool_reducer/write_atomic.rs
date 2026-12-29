// pool_reducer/write_atomic.rs — write_atomic, a replace through a hidden temporary sibling.

use super::atomic_temp_path::atomic_temp_path;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

// ─── Internal helpers ─────────────────────────────────────────────────────────

/// Atomically replaces `path` through a temporary file in the same directory.
/// A process crash or full disk mid-write must not expose a truncated destination;
/// the helper does not fsync, so power loss is not covered. This matches Swift
/// `Data.write(options: .atomic)`. Temporary names start with `.` and include
/// `.tmp-`, so they cannot match the reducer's `pool_*.json` filter.
pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);
    let (temp_path, mut file) = loop {
        let temp_path = atomic_temp_path(
            path,
            std::process::id(),
            NEXT_TEMP.fetch_add(1, Ordering::Relaxed),
        )?;
        match fs::OpenOptions::new().write(true).create_new(true).open(&temp_path) {
            Ok(file) => break (temp_path, file),
            // A PID can be reused; leave any existing temporary file untouched.
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    };
    let result = (|| {
        file.write_all(bytes)?;
        drop(file);
        fs::rename(&temp_path, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp_path);
    }
    result
}
