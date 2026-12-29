use super::*;

impl Inner {
    pub(super) fn require_activated(&mut self, step: &str) -> StorageResult<()> {
        self.refuse_inside_read_snapshot(step)?;
        match self.phase {
            OpenPhase::Admitted(_) => Err(StorageError::BackendError {
                underlying: format!("{step}: admitted storage is not activated; call activate()"),
            }),
            OpenPhase::Frozen(_) => Err(StorageError::BackendError {
                underlying: format!("{step}: frozen storage refuses writes"),
            }),
            OpenPhase::Ordinary | OpenPhase::Activated(_) => self.retry_pending_synchronous_restore(step),
        }
    }

}
