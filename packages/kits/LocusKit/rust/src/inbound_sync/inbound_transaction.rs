use super::*;

pub(super) struct InboundTransaction<'a> {
    pub(super) base: &'a dyn StorageTransaction,
    pub(super) ledger: StorageResult<bool>,
    pub(super) now: Arc<dyn Fn() -> i64 + Send + Sync>,
}
