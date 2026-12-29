use super::InvertedIndexStore;
use std::sync::PoisonError;

impl InvertedIndexStore {
    pub fn begin_writes(&self) {
        let sessions = self.sessions.lock().unwrap_or_else(PoisonError::into_inner);
        let mut sessions = self.sessions_changed.wait_while(sessions, |state| state.read_point_held || state.read_point_pending)
            .unwrap_or_else(PoisonError::into_inner);
        sessions.open += 1;
    }
}
