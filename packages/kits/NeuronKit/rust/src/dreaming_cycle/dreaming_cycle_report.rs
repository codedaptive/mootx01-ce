// dreaming_cycle/dreaming_cycle_report.rs
//
// The `DreamingCycleReport` struct.

use std::collections::BTreeMap;

use super::{ProposeFrameOut, DreamTunnelPair, DreamingDiaryEntry};

/// What one dreaming cycle did.
#[derive(Clone, Debug, PartialEq)]
pub struct DreamingCycleReport {
    pub candidates_considered: usize,
    /// Proposals filed through `propose` (THETA). REM-ALPHA files none.
    pub proposals_emitted: Vec<ProposeFrameOut>,
    /// Pairs REM-ALPHA sent to `write_dreamed_tunnels`; empty for every other cycle.
    pub dreamed_tunnel_pairs: Vec<DreamTunnelPair>,
    pub suppressed_duplicates: usize,
    pub below_threshold: usize,
    pub candidate_scores: BTreeMap<String, f32>,
    pub reward_by_target: BTreeMap<String, f32>,
    pub diary_entry: DreamingDiaryEntry,
}
