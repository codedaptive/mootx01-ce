use super::*;

impl Inner {
    pub(super) fn refuse_inside_read_snapshot(&self, step: &str) -> StorageResult<()> {
        if self.read_snapshot_owner == Some(std::thread::current().id()) {
            return Err(StorageError::BackendError {
                underlying: format!("{step}: refused inside a read snapshot"),
            });
        }
        Ok(())
    }
}
