use super::*;

pub(super) struct CeilingTransaction<'a> {
    pub(super) base: &'a dyn StorageTransaction,
    pub(super) ceiling: Arc<AtomicI64>,
}
