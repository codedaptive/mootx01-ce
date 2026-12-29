//! The `SwapFailed` error for a failed swap.

use crate::{MigrationError, UnwindReport};

/// The `SwapFailed` for a swap that failed with `cause`. The detail is the cause
/// alone when the unwind completed. Otherwise it also names what the unwind could
/// not restore, and the paths still on disk, or `none` when no path was kept.
pub(crate) fn swap_failed(cause: String, unwound: UnwindReport) -> MigrationError {
    let detail = if unwound.failures.is_empty() {
        cause
    } else {
        let kept = if unwound.kept.is_empty() {
            "none".to_string()
        } else {
            unwound.kept.join(", ")
        };
        format!(
            "{cause}; the unwind did not complete: {}; kept on disk: {kept}",
            unwound.failures.join("; ")
        )
    };
    MigrationError::SwapFailed { detail }
}
