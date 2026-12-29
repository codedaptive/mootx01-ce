use super::{AsideBuildOutcome, InvertedIndexStore};
use crate::BM25ResidentIndex;
use persistence_kit::{IsolationLevel, StorageError, StorageResult};
use std::sync::atomic::Ordering;

impl InvertedIndexStore {
    pub(crate) fn build_aside(&self, may_continue: &mut dyn FnMut() -> bool) -> StorageResult<AsideBuildOutcome> {
        self.build_aside_with_wait(true, may_continue)
    }

    pub(super) fn build_aside_with_wait(
        &self, wait: bool, may_continue: &mut dyn FnMut() -> bool,
    ) -> StorageResult<AsideBuildOutcome> {
        let token = match self.reserve_aside(self.live_counts()?, wait) {
            Ok(token) => token,
            Err(outcome) => return Ok(outcome),
        };
        #[cfg(feature = "test-seams")]
        let mut hold = self.aside_build_hold.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
        #[cfg(feature = "test-seams")]
        let may_continue: &mut dyn FnMut() -> bool = &mut || {
            if let Some(hold) = hold.take() { hold(); }
            may_continue()
        };
        loop {
            match self.read_aside(token, may_continue) {
                Ok(AsideBuildOutcome::Busy) if wait => {
                    if !self.lock_aside_log().as_ref().is_some_and(|log| log.token == token) {
                        return Ok(AsideBuildOutcome::Busy);
                    }
                    self.wait_for_read_point();
                }
                Ok(built @ AsideBuildOutcome::Built(..)) => return Ok(built),
                result => {
                    self.close_aside_log(token);
                    return result;
                }
            }
        }
    }

    fn read_aside(&self, token: u64, may_continue: &mut dyn FnMut() -> bool) -> StorageResult<AsideBuildOutcome> {
        let mut state = None;
        let mut busy = false;
        let result = self.storage.transaction(IsolationLevel::RepeatableRead, &mut |txn| {
            if !self.take_read_point() {
                busy = true;
                return Err(StorageError::BackendError { underlying: "keyword write session open".into() });
            }
            state = Self::load_state(txn.row_store().as_ref(), &mut || {
                self.open_aside_log(token) && may_continue()
            })?;
            Ok(())
        });
        if busy { return Ok(AsideBuildOutcome::Busy); }
        result?;
        if !self.lock_aside_log().as_ref().is_some_and(|log| log.token == token) {
            return Ok(if self.refused_token.load(Ordering::Acquire) == token {
                AsideBuildOutcome::Refused
            } else {
                AsideBuildOutcome::Busy
            });
        }
        match state {
            Some((terms, lengths)) => Ok(AsideBuildOutcome::Built(BM25ResidentIndex::new(&terms, &lengths), token)),
            None => Ok(AsideBuildOutcome::GaveWay),
        }
    }
}
