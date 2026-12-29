// autonomic_governor/load_dreaming_policy.rs
//
// Resolves the dreaming policy the governor starts with from its store.

use crate::dreaming_cycle::{DreamingPolicy, DreamingPolicyStore};

/// Load the dreaming policy from `store`: the stored policy when one reads
/// back, otherwise `DreamingPolicy::default()` (the `DreamingPolicy`
/// defaults in NEURONKIT_INTERFACE) for an absent or undecodable value and
/// for a failed read.
pub(super) fn load_dreaming_policy<S: DreamingPolicyStore + ?Sized>(store: &S) -> DreamingPolicy {
    match store.try_load_policy() {
        Ok(Some(policy)) => policy,
        Ok(None) => DreamingPolicy::default(),
        // A failed read keeps the defaults so the governor still starts, and
        // is logged to stderr rather than dropped. Swift AutonomicGovernor
        // logs every load error with the same text and no match on the
        // variant (a closed estate included); its governorError also writes
        // OSLog, while the Rust governor logs with eprintln! only.
        Err(error) => {
            eprintln!("AutonomicGovernor: dreaming policy load failed: {error}");
            DreamingPolicy::default()
        }
    }
}

#[cfg(test)]
#[path = "load_dreaming_policy_tests.rs"]
mod tests;
