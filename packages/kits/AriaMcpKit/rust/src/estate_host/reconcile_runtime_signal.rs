use std::collections::HashMap;
use std::time::SystemTime;

use genius_locus_kit::brain::scheduler::api::{
    SignalID as SchedulerSignalID, SignalSpec as SchedulerSignalSpec,
};
use neuron_kit::autonomic_governor::AutonomicGovernor;

/// Registers or unregisters one runtime signal so it matches its preference.
///
/// `enabled` and no registration: register what `make_spec` builds (nothing
/// when it builds nothing). Not enabled and registered: unregister. Otherwise
/// nothing to do.
pub(super) fn reconcile_runtime_signal<F>(
    governor: &mut AutonomicGovernor,
    registered: &mut HashMap<String, SchedulerSignalID>,
    name: &str,
    enabled: bool,
    now: SystemTime,
    make_spec: F,
) -> Result<(), String>
where
    F: FnOnce() -> Option<SchedulerSignalSpec>,
{
    match (enabled, registered.get(name).cloned()) {
        (false, Some(id)) => {
            governor.unregister_standing_signal(&id);
            registered.remove(name);
        }
        (true, None) => {
            if let Some(spec) = make_spec() {
                let id = governor.register_standing_signal(spec, now);
                registered.insert(name.to_string(), id);
            }
        }
        _ => {}
    }
    Ok(())
}
