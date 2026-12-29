// run_with_dreaming_state.rs
//
// Builds the dreaming daemon from a policy store for one `mootx01 dream` run,
// hands it to the run, and saves its state back through a save gate.

use genius_locus_kit::GeniusLocusKitError;
use neuron_kit::dreaming_cycle::{DreamingPolicyLoadError, DreamingPolicyStore};
use neuron_kit::{DreamingDaemon, DreamingPolicy, DreamingStateSaveGate};

use super::DreamRunError;

/// Reads the policy from `store` once, builds a `DreamingDaemon`, passes it to
/// `run` with the read's error when it failed, then saves the daemon state
/// after `run` returns, whatever it returns (an `Err` too), and returns
/// `run`'s result.
///
/// The policy read decides how the run starts, as Swift's policy restore:
/// - The estate is not open: returns `EstateNotOpen` with the step
///   "policy restore" before the daemon is built. Nothing else is read, `run`
///   is not called and nothing is saved.
/// - Any other read error: prints Swift's warning line, builds the daemon on
///   the spec defaults and passes the error to `run` as `Some`, so a due
///   REM-BETA is skipped.
/// - The read succeeds: the daemon takes the persisted policy, or the spec
///   defaults when it is absent or undecodable, and `run` gets `None`.
///
/// Past the policy, the daemon takes the persisted cycle state (idempotency
/// memory, co-recall counts, proposed-key set, EWC++ consolidation, cycle
/// counter, last-run timestamps), read once, and the persisted bandit. With no
/// persisted state or bandit, the daemon starts fresh.
///
/// The save writes the state only when it differs from the last counted save.
/// The loaded state counts as saved, so a run that leaves a loaded state
/// unchanged writes nothing. With nothing persisted, the first run writes the
/// fresh state once. A write counts only when the store's read-back equals it.
pub(crate) fn run_with_dreaming_state<T>(
    store: &mut dyn DreamingPolicyStore,
    run: impl FnOnce(&mut DreamingDaemon, Option<&DreamingPolicyLoadError>) -> Result<T, DreamRunError>,
) -> Result<T, DreamRunError> {
    let (policy, restore_failure) = match store.try_load_policy() {
        Ok(policy) => (policy.unwrap_or_default(), None),
        Err(DreamingPolicyLoadError::Glk(GeniusLocusKitError::EstateNotOpen { estate_uuid })) => {
            return Err(DreamRunError::EstateNotOpen { estate_uuid, step: "policy restore" });
        }
        Err(e) => {
            eprintln!("mootx01 dream warning: policy restore failed: {e} — using spec defaults");
            (DreamingPolicy::default(), Some(e))
        }
    };
    let mut dreaming = DreamingDaemon::new(policy);
    let (mut gate, loaded) = DreamingStateSaveGate::load_seeded(&*store);
    if let Some(state) = loaded {
        dreaming.restore_state(state);
    }
    if let Some(bandit) = store.load_bandit() {
        dreaming.set_bandit(bandit);
    }
    let result = run(&mut dreaming, restore_failure.as_ref());
    gate.save_if_changed(store, dreaming.daemon_state());
    result
}

#[cfg(test)]
#[path = "run_with_dreaming_state_tests.rs"]
mod tests;
