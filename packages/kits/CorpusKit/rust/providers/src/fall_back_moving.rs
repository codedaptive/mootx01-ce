//! The guard of a fall-back in progress, which ends its `FallBackWatch`.

use std::sync::Mutex;

use crate::fall_back_watch::FallBackWatch;

/// A fall-back in progress, held outside the state lock while its walk runs.
/// `end` ends it under the lock the caller already holds; dropped without
/// `end` (the walk panicked), it ends the fall-back itself, so no lookup waits
/// for a fall-back that will never end.
pub struct Moving<'a, S: AsMut<FallBackWatch>> {
    state: &'a Mutex<S>,
    ended: bool,
}

impl<'a, S: AsMut<FallBackWatch>> Moving<'a, S> {
    /// The guard of a fall-back already begun in `state`.
    pub fn new(state: &'a Mutex<S>) -> Self {
        Self { state, ended: false }
    }

    /// End the fall-back in `state`, the guard's state under the caller's lock.
    pub(crate) fn end(mut self, state: &mut S) {
        state.as_mut().end();
        self.ended = true;
    }
}

impl<S: AsMut<FallBackWatch>> Drop for Moving<'_, S> {
    fn drop(&mut self) {
        if self.ended { return; }
        // No unwrap: a panic in a drop that runs during a panic aborts the process.
        self.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).as_mut().end();
    }
}
