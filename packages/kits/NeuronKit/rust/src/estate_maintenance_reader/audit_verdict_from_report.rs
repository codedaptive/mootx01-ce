// estate_maintenance_reader/audit_verdict_from_report.rs
//
// The `audit_verdict_from_report` function.

use genius_locus_kit::AuditChainReport;
use crate::maintenance_decision::AuditVerdict;

/// Map an `AuditChainReport` plus its ingress-rejected-entry count to the
/// daemon's `AuditVerdict`. The report's `valid` / `first_broken_at_millis`
/// carry directly; `rejected_entry_count` comes from
/// `coordinator::verify_audit_chain_with_rejections`, which supplies both
/// from the same log replay.
pub(super) fn audit_verdict_from_report(report: &AuditChainReport, rejected_entry_count: usize) -> AuditVerdict {
    AuditVerdict {
        valid: report.valid,
        first_broken_at_millis: report.first_broken_at_millis,
        rejected_entry_count,
    }
}
