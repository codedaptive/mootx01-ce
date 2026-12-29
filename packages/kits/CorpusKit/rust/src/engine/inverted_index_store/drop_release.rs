use super::InvertedIndexStore;

impl Drop for InvertedIndexStore {
    fn drop(&mut self) {
        self.ledger.release_all(&self.ledger_owner);
    }
}
