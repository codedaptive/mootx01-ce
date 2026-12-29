//! `EstateCoordinator::consolidation_sweep`: One bounded consolidation sweep (§3.1 + §3.2 + §5.1).

use super::*;

impl EstateCoordinator {
    // MARK: - Consolidation (SPEC_CONSOLIDATION_VAGUE_RECALL §3, §5)

    /// One bounded consolidation sweep (§3.1 + §3.2 + §5.1). Returns the
    /// count of consolidation acts. `now_ms` is epoch milliseconds.
    pub fn consolidation_sweep(
        &self,
        handle: &EstateHandle,
        now_ms: i64,
        config: &crate::brain::consolidation_cycle::ConsolidationConfig,
        limit: Option<usize>,
    ) -> Result<usize, VerbDispatchError> {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        Ok(self
            .consolidation_sweep_report(handle, now_ms, config, limit)?
            .total_acts())
    }
}
