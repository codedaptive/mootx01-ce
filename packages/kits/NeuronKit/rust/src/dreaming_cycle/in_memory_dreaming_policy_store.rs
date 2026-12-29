// dreaming_cycle/in_memory_dreaming_policy_store.rs
//
// The `InMemoryDreamingPolicyStore` struct.

use super::{DreamingPolicy, DreamingDaemonState};

/// In-memory `DreamingPolicyStore` for tests and for hosts that do not
/// persist policy across process restarts.
///
/// Stores the policy and daemon cycle state in memory; both are lost when the
/// struct is dropped. The bandit uses the trait default (not persisted).
/// Production hosts override the trait to write to the estate manifest for
/// cross-restart persistence.
#[derive(Clone, Debug, Default)]
pub struct InMemoryDreamingPolicyStore {
    pub(super) stored: Option<DreamingPolicy>,
    pub(super) stored_daemon_state: Option<DreamingDaemonState>,
}
