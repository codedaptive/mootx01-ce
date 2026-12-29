// matrix/refresh/matrix_refresh_ticket.rs — a handle on one refresh pass that a
// caller waits on for its result.

use std::sync::Arc;

use super::{RefreshResult, Run};

/// A caller may wait on this ticket AFTER releasing its coordinator lock.
#[derive(Clone)]
pub struct MatrixRefreshTicket {
    pub(super) run: Arc<Run>,
}
impl MatrixRefreshTicket {
    pub fn wait(&self) -> RefreshResult {
        let mut state = self.run.result.lock().unwrap();
        while state.is_none() {
            state = self.run.done.wait(state).unwrap();
        }
        state.as_ref().unwrap().clone()
    }
}
