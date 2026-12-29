// RecallPoolAdmission: what the pool admitted from the lanes' proposals.

use std::collections::HashSet;

/// What the pool admitted from the lanes' proposals.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecallPoolAdmission {
    /// Distinct ids the lanes proposed, before the ceiling.
    pub proposed: usize,
    /// The ceiling the admission ran under.
    pub ceiling: usize,
    /// Ids beyond the ceiling, in walk order. Empty in normal use.
    pub dropped: Vec<String>,
    /// The admitted ids when anything was dropped; `None` means every
    /// proposal was admitted (the normal case, which builds no extra set).
    pub(super) admitted: Option<HashSet<String>>,
}

impl RecallPoolAdmission {
    /// Whether the pool holds `id` (a proposal that was not dropped).
    pub fn admits(&self, id: &str) -> bool {
        match &self.admitted {
            None => true,
            Some(set) => set.contains(id),
        }
    }

    /// The number of distinct ids the pool holds.
    pub fn admitted_count(&self) -> usize {
        self.proposed - self.dropped.len()
    }

    /// The log line for a drop at the ceiling, `None` when nothing was
    /// dropped.
    pub fn log_line(&self) -> Option<String> {
        let first = self.dropped.first()?;
        Some(format!(
            "unionBest pool ceiling reached: {} distinct proposals, ceiling {}, {} dropped \
             (walk order locus, graph, bm25, hamming, dense; first dropped {})",
            self.proposed,
            self.ceiling,
            self.dropped.len(),
            first
        ))
    }
}
