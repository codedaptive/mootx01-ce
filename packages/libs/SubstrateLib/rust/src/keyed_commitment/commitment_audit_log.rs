use std::collections::HashMap;

use super::KeyedCommitmentAuditEntry;

mod commitment_audit_log_impl;
mod commitment_audit_log_default;

/// Grow-only set for keyed-commitment audit entries.
///
/// Grow-only: entries can be added but never removed. Two replicas merge
/// their sets via set union and converge regardless of message order.
pub struct CommitmentAuditLog {
    /// Backing store keyed by content hash for O(1) dedupe.
    entries: HashMap<[u8; 32], KeyedCommitmentAuditEntry>,
}
