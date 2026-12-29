use std::collections::HashMap;

use genius_locus_kit::brain::scheduler::api::SignalID as SchedulerSignalID;
use neuron_kit::autonomic_governor::AutonomicGovernor;

/// Unregisters every preference-managed signal. Run when a reconciliation
/// fails (a preference cannot be read, or a signal's registration fails), so a
/// stale authorization never fires.
pub fn fail_closed_runtime_signals(
    governor: &mut AutonomicGovernor,
    registered: &mut HashMap<String, SchedulerSignalID>,
) {
    for name in super::managed_preference_signal_names::MANAGED_PREFERENCE_SIGNAL_NAMES {
        if let Some(id) = registered.get(name) {
            if governor.unregister_standing_signal(id) {
                registered.remove(name);
            }
        }
    }
}
