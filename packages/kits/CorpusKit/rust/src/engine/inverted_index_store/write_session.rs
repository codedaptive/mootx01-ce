use super::InvertedIndexStore;
use std::sync::PoisonError;

impl InvertedIndexStore {
    pub(super) fn finish_writes(&self) {
        let mut sessions = self.sessions.lock().unwrap_or_else(PoisonError::into_inner);
        sessions.open = sessions.open.saturating_sub(1);
        sessions.finished = sessions.finished.wrapping_add(1);
        if sessions.open == 0 { self.sessions_changed.notify_all(); }
    }
}
