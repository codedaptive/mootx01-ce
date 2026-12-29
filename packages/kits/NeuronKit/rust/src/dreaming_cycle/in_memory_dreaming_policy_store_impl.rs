// dreaming_cycle/in_memory_dreaming_policy_store_impl.rs
//
// Inherent impl of `InMemoryDreamingPolicyStore`.

use super::{DreamingPolicy, InMemoryDreamingPolicyStore};

impl InMemoryDreamingPolicyStore {
    /// Create an empty store, or seed it with an initial policy.
    pub fn new(initial: Option<DreamingPolicy>) -> Self {
        Self { stored: initial, stored_daemon_state: None }
    }
}
