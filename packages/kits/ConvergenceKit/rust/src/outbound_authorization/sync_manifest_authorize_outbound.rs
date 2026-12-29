use crate::{SyncRecord, SyncManifest, SyncEventKind};
use crate::types::SyncResult;

impl SyncManifest {
    pub fn authorize_outbound(&self, mut record: SyncRecord) -> SyncResult<SyncRecord> {
        if record.event == SyncEventKind::Delete || record.sync_deleted == Some(true) { return Ok(record); }
        if let Some(authorizer) = &self.outbound_authorizer {
            let allowed = match &record.values {
                Some(values) => authorizer.permits_outbound(&record.table, &values.clone().into_typed()?)?,
                None => false,
            };
            if !allowed {
                record.event = SyncEventKind::Delete;
                record.sync_deleted = Some(true);
                record.values = None;
                record.column_hlcs = None;
            }
        }
        Ok(record)
    }
}
