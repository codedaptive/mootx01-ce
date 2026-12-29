use super::*;

impl Inner {
    pub(super) fn require_transaction_allowed(&mut self, step: &str) -> StorageResult<()> {
        match self.phase {
            OpenPhase::Frozen(_) => self.refuse_inside_read_snapshot(step),
            _ => self.require_activated(step),
        }
    }
}
