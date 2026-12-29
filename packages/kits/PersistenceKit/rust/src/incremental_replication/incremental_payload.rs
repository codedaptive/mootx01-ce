//! The sync cycle's internal payload: row operations, table re-scans, and new audit events.

use super::row_op::RowOp;
use super::table_rescan::TableRescan;
use crate::audit_log::AuditEvent;

/// Payload holding dirty-row operations, whole-table reconciliations, and new
/// audit events.
pub(super) struct IncrementalPayload {
    pub(super) row_ops: Vec<RowOp>,
    pub(super) table_rescans: Vec<TableRescan>,
    pub(super) audit_events: Vec<AuditEvent>,
}
