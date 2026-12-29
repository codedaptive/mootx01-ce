//! `result_line_with_dense_dark`: the discrimination line, capped at medium on a lexical-only ranking.

use super::{result_line_base, DiscriminationLevel};

/// The AI-facing discrimination line, with optional dense-lane-dark capping.
///
/// When `dense_lane_dark` is `true` and `level` is `High`, the result is
/// capped to `Medium` and a caveat is appended — "high — clear top result"
/// is misleading on a lexical-only ranking.
pub fn result_line_with_dense_dark(level: DiscriminationLevel, dense_lane_dark: bool) -> String {
    if dense_lane_dark && level == DiscriminationLevel::High {
        // Cap: "high" on a dark-lane ranking is untrustworthy. Return medium
        // with a caveat so the calling AI prefers moot_recall_precise.
        return format!(
            "{} (semantic lane dark — ranking is lexical-only; prefer moot_recall_precise.)",
            result_line_base(DiscriminationLevel::Medium)
        );
    }
    result_line_base(level).to_string()
}
