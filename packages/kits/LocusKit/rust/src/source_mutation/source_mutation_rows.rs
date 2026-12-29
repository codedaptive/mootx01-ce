use super::SourceMutationSession;
use persistence_kit::RowStore;
use std::sync::Arc;

pub(super) struct SourceMutationRows { pub(super) base: Arc<dyn RowStore>, pub(super) session: Arc<dyn SourceMutationSession>, pub(super) now: i64 }
