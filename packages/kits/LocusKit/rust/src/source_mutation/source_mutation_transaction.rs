use super::SourceMutationSession;
use persistence_kit::storage::StorageTransaction;
use std::sync::Arc;

pub(crate) struct SourceMutationTransaction<'a> {
    pub base: &'a dyn StorageTransaction,
    pub session: Arc<dyn SourceMutationSession>,
    pub now: i64,
}
