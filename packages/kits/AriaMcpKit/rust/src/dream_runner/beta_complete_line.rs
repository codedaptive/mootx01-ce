//! `beta_complete_line`: the line a dream run prints when REM-BETA completes.

/// Swift's REM-BETA success line for the estate `name`: the line the dream run
/// prints to stderr after BETA's EWC prune, HNSW compact and generation reclaim.
pub(super) fn beta_complete_line(name: &str) -> String {
    format!("mootx01 dream: {name} complete — EWC prune, HNSW compact, generation reclaim")
}

#[cfg(test)]
#[path = "beta_complete_line_tests.rs"]
mod tests;
