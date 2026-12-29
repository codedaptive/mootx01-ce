use super::*;

pub(super) struct InboundRows {
    pub(super) base: Arc<dyn RowStore>,
    pub(super) audit: Arc<dyn AuditLog>,
    pub(super) scope: InboundScope,
    pub(super) now: Arc<dyn Fn() -> i64 + Send + Sync>,
}
