// matrix/refresh/refresh_test_seams.rs — test-only observation and parking for
// one refresh owner, compiled only under `test-seams`.

use std::sync::{Condvar, Mutex};

/// Test-only observation and parking for one refresh owner. Compiled only under
/// `test-seams`; the default build has no field, no lock and no branch.
#[derive(Default)]
pub struct RefreshTestSeams {
    state: Mutex<TestSeamState>,
    changed: Condvar,
}
#[derive(Default)]
struct TestSeamState {
    /// Armed by the test; the next pass that reaches the park point blocks there.
    park_next_pass: bool,
    /// True once a pass has blocked at the park point since the last arm.
    parked: bool,
    /// Set by the test to let the blocked pass continue to publication.
    released: bool,
    /// Requests that joined an active pass (the Coalesced disposition).
    coalesced: usize,
}
impl RefreshTestSeams {
    /// Arms the next pass to block inside `compute`, after its audit replay and
    /// before decay and publication. One-shot: a later pass runs straight through.
    pub fn arm_park_next_pass(&self) {
        let mut state = self.state.lock().unwrap();
        state.park_next_pass = true;
        state.parked = false;
        state.released = false;
    }
    /// Called by `compute` at the park point. Blocks only when armed.
    pub(super) fn park_if_armed(&self) {
        let mut state = self.state.lock().unwrap();
        if !state.park_next_pass {
            return;
        }
        state.park_next_pass = false;
        state.parked = true;
        self.changed.notify_all();
        while !state.released {
            state = self.changed.wait(state).unwrap();
        }
    }
    /// Called by the request path when a request joins an active pass.
    pub(super) fn note_coalesced(&self) {
        let mut state = self.state.lock().unwrap();
        state.coalesced += 1;
        self.changed.notify_all();
    }
    /// Waits until a pass is parked. Returns false if `watchdog` expires first;
    /// the watchdog only fires when the event never happens (a regression).
    pub fn wait_parked(&self, watchdog: std::time::Duration) -> bool {
        let state = self.state.lock().unwrap();
        let (state, _) = self
            .changed
            .wait_timeout_while(state, watchdog, |s| !s.parked)
            .unwrap();
        state.parked
    }
    /// Waits until at least `expected` requests have joined an active pass.
    /// Returns false if `watchdog` expires first.
    pub fn wait_coalesced(&self, expected: usize, watchdog: std::time::Duration) -> bool {
        let state = self.state.lock().unwrap();
        let (state, _) = self
            .changed
            .wait_timeout_while(state, watchdog, |s| s.coalesced < expected)
            .unwrap();
        state.coalesced >= expected
    }
    /// Lets the parked pass continue to publication.
    pub fn release_parked_pass(&self) {
        let mut state = self.state.lock().unwrap();
        state.released = true;
        self.changed.notify_all();
    }
}
