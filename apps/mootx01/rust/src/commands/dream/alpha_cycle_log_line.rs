//! commands/dream/alpha_cycle_log_line.rs — `alpha_cycle_log_line`, the line `run` prints after the REM-ALPHA cycle.

/// The stderr line `run` prints after the REM-ALPHA cycle on estate
/// `estate_name`. Rust twin of Swift `DreamCommand.alphaCycleLogLine(_:estateName:)`.
pub(crate) fn alpha_cycle_log_line(r: &aria_mcp::dream_runner::DreamRunResult, estate_name: &str) -> String {
    format!(
        "mootx01 dream: REM-ALPHA cycle complete — {} dreamed tunnel pair(s), {} candidate(s) considered, {} suppressed for estate '{}'",
        r.dreamed_tunnel_pairs, r.candidates_considered, r.suppressed_duplicates, estate_name
    )
}
