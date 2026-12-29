use super::*;
use std::collections::HashSet;

pub(super) struct RedactingAuditLog {
    pub(super) inner: Arc<dyn AuditLog>,
    pub(super) forms: Arc<PostgresSecretForms>,
}

impl AuditLog for RedactingAuditLog {
    fn append(&self, event: AuditEvent) -> StorageResult<()> {
        self.inner.append(event).map_err(|e| e.redacted(&self.forms))
    }

    fn append_batch(&self, events: Vec<AuditEvent>) -> StorageResult<()> {
        self.inner.append_batch(events).map_err(|e| e.redacted(&self.forms))
    }

    fn iterate(&self, after: Option<HLC>, row_id: Option<RowKey>, limit: usize) -> StorageResult<Vec<AuditEvent>> {
        self.inner.iterate(after, row_id, limit).map_err(|e| e.redacted(&self.forms))
    }

    fn events_for_row(&self, row_id: RowKey) -> StorageResult<Vec<AuditEvent>> {
        self.inner.events_for_row(row_id).map_err(|e| e.redacted(&self.forms))
    }

    fn row_ids_with_audit_verbs(&self, row_ids: &[RowKey], verbs: &[&str]) -> StorageResult<HashSet<RowKey>> {
        self.inner.row_ids_with_audit_verbs(row_ids, verbs).map_err(|e| e.redacted(&self.forms))
    }

    fn count(&self) -> StorageResult<usize> {
        self.inner.count().map_err(|e| e.redacted(&self.forms))
    }
}
