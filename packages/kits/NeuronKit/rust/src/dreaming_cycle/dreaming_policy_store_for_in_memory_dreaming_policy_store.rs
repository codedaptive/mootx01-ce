// dreaming_cycle/dreaming_policy_store_for_in_memory_dreaming_policy_store.rs
//
// `DreamingPolicyStore` for `InMemoryDreamingPolicyStore`.

use super::{
    DreamingDaemonState, DreamingPolicy, DreamingPolicyLoadError, DreamingPolicyStore,
    InMemoryDreamingPolicyStore,
};

impl DreamingPolicyStore for InMemoryDreamingPolicyStore {
    /// An in-memory read cannot fail.
    fn try_load_policy(&self) -> Result<Option<DreamingPolicy>, DreamingPolicyLoadError> {
        Ok(self.stored)
    }

    fn save_policy(&mut self, policy: DreamingPolicy) {
        self.stored = Some(policy);
    }

    /// Persist daemon cycle state in memory. The stored state is returned by
    /// subsequent `load_daemon_state()` calls so tests can verify the full
    /// save/load round-trip.
    fn save_daemon_state(&mut self, state: DreamingDaemonState) {
        self.stored_daemon_state = Some(state);
    }

    /// Return the previously saved daemon cycle state, or `None` if none has
    /// been saved since this store was created.
    fn load_daemon_state(&self) -> Option<DreamingDaemonState> {
        self.stored_daemon_state.clone()
    }
}
