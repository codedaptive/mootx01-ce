use super::{Leader, ModelHostError, failure_status, publish_flight};

impl<T: Clone> Drop for Leader<'_, T> {
    fn drop(&mut self) {
        if !self.armed { return; }
        let failure = {
            let mut state = self.host.state();
            let failure = if self.discardable && state.is_discarded(self.model, self.epoch) {
                ModelHostError::Unloaded(self.model.into())
            } else {
                let failure = ModelHostError::Failed(format!("{}: load panicked", self.model));
                state.record(self.model, failure_status(self.model, &failure));
                failure
            };
            (self.flights)(&mut *state).remove(self.model);
            state.forget_landed_unless_loading(self.model);
            failure
        };
        publish_flight(&self.flight, Err(failure));
    }
}
