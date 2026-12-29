// audit/recovery/audit_recovery_result.rs — a rebuilt projection with its
// replay and per-tier row counts.

use super::super::log::AuditTier;
use super::super::projection::UnifiedProjection;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuditRecoveryResult {
    pub projection: UnifiedProjection,
    pub entries_replayed: usize,
    pub rows_rebuilt: usize,
    pub locus_rows: usize,
    pub rag_rows: usize,
}

impl AuditRecoveryResult {
    pub(super) fn from(projection: UnifiedProjection, entries_replayed: usize) -> Self {
        let rows_rebuilt = projection.count();
        let locus_rows = projection
            .rows
            .values()
            .filter(|r| r.tier == AuditTier::Locus)
            .count();
        let rag_rows = projection
            .rows
            .values()
            .filter(|r| r.tier == AuditTier::Rag)
            .count();
        Self {
            projection,
            entries_replayed,
            rows_rebuilt,
            locus_rows,
            rag_rows,
        }
    }
}
