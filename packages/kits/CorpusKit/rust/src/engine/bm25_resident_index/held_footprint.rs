use super::BM25ResidentIndex;

impl BM25ResidentIndex {
    pub fn held_footprint(&self) -> u64 {
        self.held_footprint_after(&[])
    }
}
