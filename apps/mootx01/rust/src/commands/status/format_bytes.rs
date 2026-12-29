//! commands/status/format_bytes.rs — `format_bytes`, the estate file size `run` prints.

/// Integer-division byte formatting, matching the Swift formatBytes.
pub(super) fn format_bytes(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{} KB", bytes / 1024)
    } else {
        format!("{} MB", bytes / (1024 * 1024))
    }
}
