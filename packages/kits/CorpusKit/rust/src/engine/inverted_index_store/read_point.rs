use super::{AsideLog, InvertedIndexStore};
use crate::{BM25ResidentIndex, KeywordPostingsChange};
use std::sync::atomic::Ordering;
use std::sync::{MutexGuard, PoisonError};

impl InvertedIndexStore {
    pub(super) fn lock_aside_log(&self) -> MutexGuard<'_, Option<AsideLog>> {
        self.aside_log.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn take_read_point(&self) -> bool {
        let mut sessions = self.sessions.lock().unwrap_or_else(PoisonError::into_inner);
        if sessions.open != 0 { return false; }
        sessions.read_point_held = true;
        sessions.read_point_pending = false;
        true
    }

    pub(super) fn wait_for_read_point(&self) {
        let mut sessions = self.sessions.lock().unwrap_or_else(PoisonError::into_inner);
        sessions.read_point_pending = true;
        while sessions.open != 0 {
            sessions = self.sessions_changed.wait(sessions).unwrap_or_else(PoisonError::into_inner);
        }
    }

    fn release_read_point(&self) {
        let mut sessions = self.sessions.lock().unwrap_or_else(PoisonError::into_inner);
        sessions.read_point_held = false;
        sessions.read_point_pending = false;
        self.sessions_changed.notify_all();
    }

    pub(super) fn open_aside_log(&self, token: u64) -> bool {
        let mut slot = self.lock_aside_log();
        let Some(log) = slot.as_mut().filter(|log| log.token == token) else { return false };
        if log.changes.is_none() {
            log.changes = Some(Vec::new());
            self.release_read_point();
        }
        true
    }

    pub(super) fn discard_aside(&self, slot: &mut Option<AsideLog>) {
        *slot = None;
        self.ledger.release(&self.ledger_owner, Self::ASIDE_KEY);
        self.release_read_point();
    }

    pub(super) fn close_aside_log(&self, token: u64) {
        let mut slot = self.lock_aside_log();
        if slot.as_ref().is_some_and(|log| log.token == token) { self.discard_aside(&mut slot); }
    }

    pub(super) fn logged_changes(&self, token: u64, offset: usize) -> Option<Vec<KeywordPostingsChange>> {
        let slot = self.lock_aside_log();
        let log = slot.as_ref().filter(|log| log.token == token)?;
        Some(log.changes.as_ref()?[offset..].to_vec())
    }

    pub(super) fn publish_caught_up(&self, mut index: BM25ResidentIndex, token: u64, offset: usize) -> bool {
        let mut resident = self.lock_resident();
        let mut slot = self.lock_aside_log();
        let Some(log) = slot.as_ref().filter(|log| log.token == token) else { return false };
        let applied = log.changes.as_ref().is_some_and(|changes| {
            changes[offset..].iter().all(|change| index.apply(change))
        });
        self.discard_aside(&mut slot);
        if !applied { return false; }
        if !self.reserve(index.held_footprint()) {
            self.refused_token.store(token, Ordering::Release);
            if resident.is_none() { self.refused.store(true, Ordering::Release); }
            return false;
        }
        *self.lock_counts() = Some(index.corpus_counts());
        *resident = Some(index);
        self.mark_resident();
        true
    }
}
