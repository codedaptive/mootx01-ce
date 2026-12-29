//! The size of a file, for maintenance statistics.

use super::*;

/// Size on disk of `path`, or 0 when absent / in-memory.
pub(super) fn maintenance_file_bytes(path: &str) -> i64 {
    if path.is_empty() || path.starts_with(":memory:") {
        return 0;
    }
    std::fs::metadata(path).map(|m| m.len() as i64).unwrap_or(0)
}
