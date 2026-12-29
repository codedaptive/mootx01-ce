use super::InvertedIndexStore;
use crate::BM25ResidentIndex;

impl InvertedIndexStore {
    pub fn inspect_resident<R>(&self, f: impl FnOnce(Option<&BM25ResidentIndex>) -> R) -> R {
        f(self.lock_resident().as_ref())
    }
}
