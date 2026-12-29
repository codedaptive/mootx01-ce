// audit/log/unified_audit_log/ingress.rs — construction and the verified
// ingress paths of the log: `add` and `merge`.

use std::collections::BTreeMap;

use super::super::UnifiedAuditEntry;
use super::UnifiedAuditLog;

impl UnifiedAuditLog {
    pub fn new() -> Self {
        Self {
            entries: BTreeMap::new(),
            rejected_count: 0,
        }
    }

    pub fn with_entries<I: IntoIterator<Item = UnifiedAuditEntry>>(entries: I) -> Self {
        let mut log = Self::new();
        for e in entries {
            log.add(e);
        }
        log
    }

    /// Add a single entry. Idempotent for honest entries.
    ///
    /// Security: the entry's SHA-256 content id is
    /// recomputed from its wire encoding before insertion. If the
    /// recomputed id does not match `entry.id`, the entry is rejected,
    /// `rejected_count` is incremented, and the entry is not inserted.
    /// This prevents a peer supplying a forged (same-id, different-
    /// content) entry from overwriting an honest one in the G-Set,
    /// which would break CRDT convergence and constitute audit forgery.
    /// Federation peer-log merge relies on this defence; any future
    /// non-local audit ingress must route through `add` or `merge` to
    /// obtain it.
    pub fn add(&mut self, entry: UnifiedAuditEntry) {
        if !entry.content_id_matches() {
            // Legitimate entries always pass because new() computes
            // the id from the same wire_bytes path used here.
            self.rejected_count += 1;
            return;
        }
        self.entries.insert(entry.id, entry);
    }

    /// Number of entries rejected at ingress on this log instance. See the
    /// `rejected_count` field doc for the rationale.
    pub fn rejected_count(&self) -> usize {
        self.rejected_count
    }

    /// CRDT join. Merging two G-Sets is set union over entry IDs.
    ///
    /// FEDERATION BOUNDARY NOTE: This method is the structural gate
    /// that future federation peer-log merge relies on. Every entry
    /// from a peer-supplied log must route through `merge` (or `add`)
    /// to obtain the content-id verification. Do not add alternative
    /// ingress paths that bypass this check.
    ///
    /// Routes each entry through `add` so the content-id verification
    /// is applied uniformly on every ingress path.
    pub fn merge(&mut self, other: &UnifiedAuditLog) {
        for entry in other.entries.values() {
            self.add(entry.clone());  // validated ingress — forged entries dropped
        }
    }
}
