use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;
use crate::ModelComputeUnit;
use super::{ChildSetup, MootAIModelChild, Shared, State};

impl MootAIModelChild {
    pub(super) const ATTEMPTS: u32 = 2;
    pub(super) const ENDED_WITHIN: Duration = Duration::from_secs(1);
    pub(super) const GRACEFUL_EXIT: Duration = Duration::from_secs(5);
    pub(super) const POLL: Duration = Duration::from_millis(20);
    pub(super) const VERSION_REFUSAL: &'static str = "unsupported mootai protocol ";

    pub(super) fn new(model: &str, requested_unit: Option<ModelComputeUnit>, setup: Arc<ChildSetup>) -> Self {
        let state = State { start_unit: requested_unit, ..State::default() };
        Self { shared: Arc::new(Shared { model: model.into(), requested_unit, setup, state: Mutex::new(state),
            changed: Condvar::new() }) }
    }

    pub(super) fn child_launches(&self) -> u64 { self.read(|st| st.launches) }

    pub(super) fn requests_in_flight(&self) -> usize { self.read(|st| st.in_flight.len()) }

    pub(super) fn is_running(&self) -> bool { self.read(|st| st.child.is_some()) }
}
