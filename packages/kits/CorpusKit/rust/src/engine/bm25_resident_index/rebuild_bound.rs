use super::{rebuild_bound_floor::BM25_REBUILD_BOUND_FLOOR, BM25ResidentIndex};

impl BM25ResidentIndex {
    pub(crate) fn passes_rebuild_bound(&self) -> bool {
        self.overlay.docs.len() + self.masked_documents()
            > BM25_REBUILD_BOUND_FLOOR.max(self.main.num_docs / 10)
    }
}
