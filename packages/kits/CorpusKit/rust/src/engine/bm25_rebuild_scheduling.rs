pub(crate) trait BM25RebuildScheduling: Send + Sync {
    fn schedule_rebuild(&self);
}
