use std::collections::HashMap;
use std::time::SystemTime;

use genius_locus_kit::brain::scheduler::api::{
    SignalID as SchedulerSignalID, SignalSpec as SchedulerSignalSpec,
};
use genius_locus_kit::brain::signals::FactExtractionSignal;
use neuron_kit::autonomic_governor::AutonomicGovernor;

use super::fact_extraction_resolve_latch::FactExtractionResolveLatch;
use super::reconcile_runtime_signal::reconcile_runtime_signal;

impl FactExtractionResolveLatch {
    pub fn new(start_on: bool, start_cycle_built: bool, start_signal_registered: bool) -> Self {
        Self { latched: start_on && !start_cycle_built && !start_signal_registered }
    }

    /// Reconciles signal 14 through `reconcile_runtime_signal`, calling
    /// `rebuild` only when the latch is clear.
    pub fn reconcile<F: FnOnce() -> Option<SchedulerSignalSpec>>(
        &mut self,
        governor: &mut AutonomicGovernor,
        registered: &mut HashMap<String, SchedulerSignalID>,
        enabled: bool,
        now: SystemTime,
        rebuild: F,
    ) -> Result<(), String> {
        let name = FactExtractionSignal::SIGNAL_NAME;
        if !enabled {
            self.latched = false;
        }
        let latched = &mut self.latched;
        reconcile_runtime_signal(governor, registered, name, enabled, now, || {
            if *latched {
                return None;
            }
            let spec = rebuild();
            *latched = spec.is_none();
            spec
        })?;
        if registered.contains_key(name) {
            self.latched = false;
        }
        Ok(())
    }
}
