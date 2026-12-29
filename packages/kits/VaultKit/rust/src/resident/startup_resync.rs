//! `ServiceInner::startup_resync`: the resync a `start` runs before watching.

use std::collections::HashMap;
use std::time::SystemTime;

use super::service_inner::ServiceInner;

impl ServiceInner {
    /// Import the whole vault, drain the vault changes made since `baseline`
    /// (`drain_startup_window`), then run the estate push, inside `start`'s
    /// admitted cycle. Returns the drain's snapshot, the watcher's starting
    /// snapshot. The baselines, stale-path texts, read texts and any
    /// outstanding failed import are cleared first; the rejection holds and every record
    /// are kept. The import reads the export manifest and decides each note
    /// with no baseline and a startup lineage by `RestartDecision` (S-35, S-36); a manifest that
    /// cannot be read leaves every path stampless, never failing the start.
    /// A failed import keeps startup classification until a retry succeeds,
    /// and the push defers the write while it stands.
    ///
    /// This is the one place a start resyncs, so a decision on how a restart
    /// resyncs belongs in this function.
    pub(super) fn startup_resync(
        &self,
        baseline: HashMap<String, Option<SystemTime>>,
    ) -> HashMap<String, Option<SystemTime>> {
        {
            let mut state = self.shared.lock();
            state.baselines.clear();
            state.read_texts.clear();
            state.failed_import = None;
        }
        self.import_vault_to_estate(None, true);
        let drained = self.drain_startup_window(baseline);
        self.export_estate_to_vault();
        drained
    }
}
