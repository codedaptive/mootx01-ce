//! The Display text of `VerificationCounts`.

use crate::VerificationCounts;
use std::fmt;

impl fmt::Display for VerificationCounts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "drawers={} kg_facts={} tunnels={} recall_trace={}",
            self.drawers, self.kg_facts, self.tunnels, self.recall_traces
        )
    }
}
