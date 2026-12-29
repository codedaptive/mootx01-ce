use super::InvertedIndexStore;

impl InvertedIndexStore {
    pub fn abandon_writes(&self) {
        self.finish_writes();
    }
}
