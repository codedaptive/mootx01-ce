//! `DreamRunResult`'s constructor for an empty run and its ALPHA recorder.

use super::DreamRunResult;

impl DreamRunResult {
    pub(super) fn nothing_ran() -> Self {
        Self {
            cycle_ran: false,
            proposals_emitted: 0,
            candidates_considered: 0,
            dreamed_tunnel_pairs: 0,
            suppressed_duplicates: 0,
            theta_ran: false,
            theta_proposals_emitted: 0,
        }
    }

    pub(super) fn record_alpha(&mut self, report: &neuron_kit::DreamingCycleReport) {
        self.cycle_ran = true;
        self.proposals_emitted = report.proposals_emitted.len();
        self.candidates_considered = report.candidates_considered;
        self.dreamed_tunnel_pairs = report.dreamed_tunnel_pairs.len();
        self.suppressed_duplicates = report.suppressed_duplicates;
    }
}
