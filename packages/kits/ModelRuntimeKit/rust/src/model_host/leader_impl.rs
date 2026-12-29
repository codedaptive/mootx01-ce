use super::{HostState, Leader, ModelHostError, Settled, publish_flight};

impl<T: Clone> Leader<'_, T> {
    /// Runs `settle` and unlists the flight under one host lock, so no call finds
    /// the flight listed after its value is stored or its state recorded; then
    /// unloads a discarded load's backend with no host lock held, and publishes the
    /// outcome to the joiners.
    pub(super) fn finish(mut self, settle: impl FnOnce(&mut HostState, u64) -> Settled<T>) -> Result<T, ModelHostError> {
        self.armed = false;
        let Settled { outcome, orphan } = {
            let mut state = self.host.state();
            let settled = settle(&mut state, self.epoch);
            (self.flights)(&mut *state).remove(self.model);
            state.forget_landed_unless_loading(self.model);
            settled
        };
        if let Some(mut backend) = orphan { backend.unload(); }
        publish_flight(&self.flight, outcome.clone());
        outcome
    }
}
