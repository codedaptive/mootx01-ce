//! `DreamRunResult`: what one `run_one_dreaming_cycle_with_after_open` call ran and counted.

/// Result of a `run_one_dreaming_cycle_with_after_open` call.
#[derive(Debug)]
pub struct DreamRunResult {
    /// True if REM-ALPHA ran (queue was non-empty and the cycle executed).
    /// False if the queue was empty or could not be mounted (nothing to do).
    pub cycle_ran: bool,
    /// Number of proposals emitted by the ALPHA cycle. Always 0, since
    /// REM-ALPHA files no proposals.
    pub proposals_emitted: usize,
    /// Number of candidates considered by the ALPHA cycle. 0 when `cycle_ran` is false.
    pub candidates_considered: usize,
    /// Number of dreamed tunnel pairs REM-ALPHA sent to the sink. 0 when
    /// `cycle_ran` is false.
    pub dreamed_tunnel_pairs: usize,
    /// Number of ALPHA candidates suppressed as duplicates. 0 when `cycle_ran`
    /// is false.
    pub suppressed_duplicates: usize,
    /// True if REM-THETA ran (cadence was due). Proposals are counted in
    /// `theta_proposals_emitted`.
    pub theta_ran: bool,
    /// Number of proposals emitted by the THETA cycle. 0 when `theta_ran` is false.
    pub theta_proposals_emitted: usize,
}
