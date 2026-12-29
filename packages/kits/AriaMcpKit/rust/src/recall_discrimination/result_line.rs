//! `result_line`: the AI-facing discrimination line for a level.

use super::{result_line_base, DiscriminationLevel};

/// The AI-facing discrimination line to append to a ranked recall result.
///
/// Wording is factual and action-oriented so the calling AI knows what to do,
/// not just what the level is. Use `result_line_with_dense_dark` when the
/// dense-lane status is known (i.e. for `moot_memory_search`).
pub fn result_line(level: DiscriminationLevel) -> &'static str {
    result_line_base(level)
}
