use super::{AsideBuildOutcome, InvertedIndexStore};
use persistence_kit::StorageResult;
use std::sync::atomic::Ordering;
use std::sync::TryLockError;

impl InvertedIndexStore {
    pub(super) fn cold_build(&self) -> StorageResult<()> {
        let _guard = match self.cold_build_lock.try_lock() {
            Ok(guard) => guard,
            Err(TryLockError::Poisoned(error)) => error.into_inner(),
            Err(TryLockError::WouldBlock) => return Ok(()),
        };
        if !self.builds_on_query() { return Ok(()); }
        let result = self.build_aside_with_wait(false, &mut || true);
        if matches!(result, Ok(AsideBuildOutcome::Busy)) { return Ok(()); }
        self.cold_build_done.store(true, Ordering::Release);
        let outcome = match result {
            Ok(AsideBuildOutcome::Built(index, token)) => {
                if self.catch_up_and_publish(index, token) { return Ok(()); }
                Ok(())
            }
            Ok(_) => Ok(()),
            Err(error) => Err(error),
        };
        let schedule = {
            let mut resident = self.lock_resident();
            resident.is_none() && self.drop_resident(&mut resident, false)
        };
        if schedule { self.schedule_rebuild(); }
        outcome
    }
}
