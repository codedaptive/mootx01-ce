// audit/recovery/audit_recovery.rs — rebuild a projection from the log (whole,
// as of an HLC, or streamed) and verify it against a reference.

use super::super::log::{UnifiedAuditEntry, UnifiedAuditLog};
use super::super::projection::{AuditProjectionFold, UnifiedProjection, UnifiedProjectionKey};
use super::{AuditRecoveryDivergence, AuditRecoveryResult, RowMismatch};
use substrate_types::hlc::HLC;

pub struct AuditRecovery;

impl AuditRecovery {
    pub fn rebuild(log: &UnifiedAuditLog) -> AuditRecoveryResult {
        let projection = AuditProjectionFold::project(log);
        AuditRecoveryResult::from(projection, log.count())
    }

    pub fn rebuild_as_of(log: &UnifiedAuditLog, cutoff: HLC) -> AuditRecoveryResult {
        let truncated = log.entries_as_of(cutoff);
        let entry_count = truncated.len();
        let log_slice = UnifiedAuditLog::with_entries(truncated);
        let projection = AuditProjectionFold::project(&log_slice);
        AuditRecoveryResult::from(projection, entry_count)
    }

    pub fn rebuild_streaming<I: IntoIterator<Item = UnifiedAuditEntry>>(
        entries: I,
    ) -> AuditRecoveryResult {
        let mut log = UnifiedAuditLog::new();
        for entry in entries {
            log.add(entry);
        }
        Self::rebuild(&log)
    }

    pub fn verify(
        rebuilt: &UnifiedProjection,
        reference: &UnifiedProjection,
    ) -> AuditRecoveryDivergence {
        let mut mismatches = Vec::new();
        let mut keys: Vec<UnifiedProjectionKey> = rebuilt.rows.keys().copied().collect();
        for k in reference.rows.keys() {
            if !keys.contains(k) {
                keys.push(*k);
            }
        }
        for key in keys {
            let r = rebuilt.rows.get(&key).cloned();
            let e = reference.rows.get(&key).cloned();
            if r != e {
                mismatches.push(RowMismatch {
                    key,
                    expected: e,
                    rebuilt: r,
                });
            }
        }
        AuditRecoveryDivergence { mismatches }
    }
}
