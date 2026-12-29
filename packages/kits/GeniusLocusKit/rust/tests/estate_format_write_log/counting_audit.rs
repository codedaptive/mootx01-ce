use std::collections::HashSet;
use std::sync::Arc;

use persistence_kit::audit_log::{AuditEvent, AuditLog};
use persistence_kit::error::StorageResult;
use persistence_kit::types::RowKey;
use substrate_types::hlc::HLC;

use super::write_log::WriteLog;

/// A forwarding `AuditLog` that records its appends in the shared log; reads
/// are forwarded and not recorded.
pub(super) struct CountingAudit {
    pub(super) inner: Arc<dyn AuditLog>,
    pub(super) log: WriteLog,
}

impl AuditLog for CountingAudit {
    fn append(&self, event: AuditEvent) -> StorageResult<()> {
        self.log.record("audit.append");
        self.inner.append(event)
    }

    fn append_batch(&self, events: Vec<AuditEvent>) -> StorageResult<()> {
        self.log.record("audit.append_batch");
        self.inner.append_batch(events)
    }

    fn iterate(
        &self,
        after: Option<HLC>,
        row_id: Option<RowKey>,
        limit: usize,
    ) -> StorageResult<Vec<AuditEvent>> {
        self.inner.iterate(after, row_id, limit)
    }

    fn events_for_row(&self, row_id: RowKey) -> StorageResult<Vec<AuditEvent>> {
        self.inner.events_for_row(row_id)
    }

    fn row_ids_with_audit_verbs(
        &self,
        row_ids: &[RowKey],
        verbs: &[&str],
    ) -> StorageResult<HashSet<RowKey>> {
        self.inner.row_ids_with_audit_verbs(row_ids, verbs)
    }

    fn count(&self) -> StorageResult<usize> {
        self.inner.count()
    }
}
