use persistence_kit::{StoragePredicate, TypedValue};

use super::PersistenceKitBackend;
use crate::error::QueueError;
use crate::job::{JobId, SessionId};

impl PersistenceKitBackend {
    pub(super) fn release_claimed(&self, job_id: &JobId, session: &SessionId) -> Result<(), QueueError> {
        let moved = self.return_claimed_to_new(StoragePredicate::And(vec![
            StoragePredicate::Eq(Self::col("id"), TypedValue::Text(job_id.0.clone())),
            StoragePredicate::Eq(Self::col("session_id"), TypedValue::Text(session.0.clone())),
        ]))?;
        if moved == 0 {
            return Err(QueueError::JobNotFound(job_id.0.clone()));
        }
        Ok(())
    }
}
